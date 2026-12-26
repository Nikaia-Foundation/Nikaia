//! **A buffer's free room as two pointers**, so that the common append is a
//! compare and a copy, with no borrow flag, no bounds check and no length to
//! rebuild ([ADR-218](../../../docs/specification/adr/adr-218.md) D4).
//!
//! The caller is `nikaia-std`'s standard output (`io.rs`,
//! [ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)
//! D5.1): one [`Window`] per thread, in a `const` thread-local with no
//! destructor, so reaching it costs no check either. A `print` of a text or
//! `Bytes` value outside every call copies into the open window
//! ([`Window::put`]); everything else takes the memory out by value
//! ([`Window::take`]), works on a plain `Vec<u8>` and its length, and gives it
//! back ([`Window::give`]), opening the window again or not.
//!
//! ```rust
//! static OPEN: byte_window::Gate = byte_window::Gate::new(0);
//! let window = byte_window::Window::new();
//! assert!(!window.put(b"no memory yet", false, &OPEN));
//! window.give(vec![0; 16], 0, true);
//! assert!(window.put(b"hello", true, &OPEN));
//! let (mem, used) = window.take();
//! assert_eq!(&mem[..used], b"hello\n");
//! assert!(!window.put(b"taken", false, &OPEN));
//! window.give(mem, used, true);
//! drop(window.take());
//! ```
//!
//! While the memory is taken the window holds none and is closed, so a put
//! from inside the taker's work (a `Display` that prints) finds no room and
//! goes the caller's slow way. A window holding memory when its thread ends
//! leaks it: the caller takes it back in its own destructor.

#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use core::cell::Cell;
use core::sync::atomic::{AtomicUsize, Ordering};

/// **A state shared by every thread that opens every [`Window`] in state 0
/// and closes them in any other**: one word, 0 when open and [`CLOSED`] with
/// the state in its low byte else, so [`Window::put`] adds it to the piece's
/// length and one compare tests both. The word is never above `CLOSED | 255`
/// and a length at most `isize::MAX + 1`, so the sum does not wrap (on
/// x86-64; elsewhere it is checked). It closes every window: the word exceeds
/// the room of any allocation.
pub struct Gate(AtomicUsize);

/// The bit of a closed [`Gate`]'s word, above the room of any window. On
/// x86-64 `2^62`, above the `2^57` bytes of its address space and low enough
/// that [`limit`]'s unchecked sum does not wrap; elsewhere the top bit, above
/// `isize::MAX`, the most an allocation holds, on every pointer width (`2^31`
/// on a 32-bit target), with [`limit`]'s sum checked.
#[cfg(target_arch = "x86_64")]
const CLOSED: usize = 1 << 62;
#[cfg(not(target_arch = "x86_64"))]
const CLOSED: usize = 1 << (usize::BITS - 1);

const fn word(state: u8) -> usize {
    match state {
        0 => 0,
        _ => CLOSED | state as usize,
    }
}

impl Gate {
    /// A gate in `state`.
    pub const fn new(state: u8) -> Gate {
        Gate(AtomicUsize::new(word(state)))
    }

    /// The state, read with no ordering of other memory (`Relaxed`).
    #[inline]
    pub fn get(&self) -> u8 {
        self.0.load(Ordering::Relaxed) as u8
    }

    /// The state set to `state` (`Relaxed`).
    pub fn set(&self, state: u8) {
        self.0.store(word(state), Ordering::Relaxed);
    }

    /// The state set to `to` where it is `from` (`Relaxed`).
    pub fn set_if(&self, from: u8, to: u8) {
        let _ = self
            .0
            .compare_exchange(word(from), word(to), Ordering::Relaxed, Ordering::Relaxed);
    }
}

/// **A buffer whose free room is `cur..base + cap`.** It holds the memory of
/// a `Vec<u8>` given to it (`base`, `len`, `cap`), of which `base..cur` is
/// written, so room the `Vec` never initialized needs no zeroing first.
/// `stop` is `base + cap`; `end` is null while the window is closed and
/// `stop` while it is open: [`Window::put`] writes only into an open window,
/// [`Window::put_in`] into any. With no memory, `cap` is 0 and `base`, `cur`
/// and `stop` are one dangling pointer, so the room is 0 either way.
///
/// The invariant every method keeps: `cap` is 0, `len` 0 and `base`, `cur`
/// and `stop` one dangling pointer that owns nothing, or `base` is the pointer of a `Vec<u8>` of length
/// `len` and capacity `cap` this window owns, `stop` is `base + cap`, `base
/// <= cur <= stop` and `base..max(len, cur - base)` is initialized (the
/// `Vec`'s length, and what the puts wrote from `cur` on); `end` is null or
/// `stop`.
pub struct Window {
    base: Cell<*mut u8>,
    len: Cell<usize>,
    cap: Cell<usize>,
    cur: Cell<*mut u8>,
    stop: Cell<*mut u8>,
    end: Cell<*mut u8>,
}

impl Default for Window {
    fn default() -> Self {
        Self::new()
    }
}

/// **`next`'s address plus the gate's `word`, or `None` where that wraps**,
/// `next` being the window's `cur` plus a piece's length `n`. On x86-64 it
/// cannot: a user-space address has bit 63 clear, so `cur` is below `2^63`;
/// `n` is a slice's length plus one and the slice lies in that address space,
/// below `2^57` bytes even with five-level paging; and the word is at most
/// `CLOSED | 255 = 2^62 + 255`. The sum stays below
/// `2^63 + 2^57 + 2^62 + 256 < 2^64`. Elsewhere it is checked, each addition
/// apart: there the word's bit is the top one.
#[inline(always)]
fn limit(cur: *mut u8, n: usize, word: usize) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    {
        Some(cur.wrapping_add(n).addr() + word)
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        cur.addr().checked_add(n)?.checked_add(word)
    }
}

impl Window {
    /// A window with no memory, closed.
    pub const fn new() -> Window {
        Window {
            base: Cell::new(core::ptr::dangling_mut()),
            len: Cell::new(0),
            cap: Cell::new(0),
            cur: Cell::new(core::ptr::dangling_mut()),
            stop: Cell::new(core::ptr::dangling_mut()),
            end: Cell::new(core::ptr::null_mut()),
        }
    }

    /// **`data`, and a line end where `newline` says, appended** when
    /// `gate` is in state 0 and the window open with more room than that,
    /// and `true`; else nothing is written and `false`. The room is strictly
    /// larger than the piece, so a closed window refuses even an empty one,
    /// and a piece as long as the whole memory never goes in.
    #[inline(always)]
    pub fn put(&self, data: &[u8], newline: bool, gate: &Gate) -> bool {
        let cur = self.cur.get();
        // On x86-64 `n` is at most `isize::MAX + 1` and the gate's word at
        // most `CLOSED | 255`: their sum does not wrap; elsewhere `limit`
        // checks it.
        let n = data.len() + usize::from(newline);
        match limit(cur, n, gate.0.load(Ordering::Relaxed)) {
            Some(limit) if limit < self.end.get().addr() => {}
            _ => return false,
        }
        // SAFETY: `cur + n < end`, so the window is open and `end` is `stop`,
        // the memory's end, which is above `cur` only where the window holds
        // memory (the invariant): `cur..end` lies in
        // the allocation this window owns (the invariant), nobody else can
        // reach it (the memory is handed out only by `take`, which leaves the
        // window without it), so it does not overlap `data`, and `n` bytes
        // fit.
        unsafe {
            core::ptr::copy_nonoverlapping(data.as_ptr(), cur, data.len());
            if newline {
                cur.add(data.len()).write(b'\n');
            }
        }
        // `cur + n` is in bounds (above); written as in `limit`, so the two
        // are one addition.
        self.cur.set(cur.wrapping_add(n));
        true
    }

    /// **The memory and how much of it is written**, taken out: the window
    /// holds none afterwards and is closed. The `Vec`'s length is what was
    /// initialized, its own or written since. With none held, an empty `Vec`.
    #[inline]
    pub fn take(&self) -> (Vec<u8>, usize) {
        self.taken().unwrap_or_default()
    }

    /// [`Window::take`], `None` where the window holds no memory, so a caller
    /// that keeps memory of its own while the window holds none finds it so
    /// with one compare.
    #[inline]
    pub fn taken(&self) -> Option<(Vec<u8>, usize)> {
        let cap = self.cap.replace(0);
        if cap == 0 {
            return None;
        }
        let base = self.base.replace(core::ptr::dangling_mut());
        let cur = self.cur.replace(core::ptr::dangling_mut());
        self.stop.set(core::ptr::dangling_mut());
        self.end.set(core::ptr::null_mut());
        let used = cur.addr() - base.addr();
        let len = self.len.replace(0).max(used);
        // SAFETY: `base` and `cap` are those of a `Vec<u8>` this window
        // owned, and its first `len` bytes are initialized (the invariant);
        // `cap` is 0 now, so it is rebuilt once.
        let mem = unsafe { Vec::from_raw_parts(base, len, cap) };
        Some((mem, used))
    }

    /// **The memory given back**, `used` bytes of it written (at most its
    /// length), the window open where `open` says, up to its capacity. Memory the window still
    /// held is dropped first.
    #[inline]
    pub fn give(&self, mem: Vec<u8>, used: usize, open: bool) {
        drop(self.take());
        let mut mem = core::mem::ManuallyDrop::new(mem);
        let len = mem.len();
        let cap = mem.capacity();
        // With `cap` 0 the `Vec` owns no allocation, its pointer is dangling
        // and `len` and `used` are 0: the window holds no memory.
        let used = used.min(len);
        let base = mem.as_mut_ptr();
        self.len.set(len);
        self.cap.set(cap);
        self.base.set(base);
        // SAFETY: `used <= len <= cap` and `cap` bytes are allocated at
        // `base`, the memory of the `Vec` this window now owns; with `cap` 0
        // both offsets are 0.
        let (cur, stop) = unsafe { (base.add(used), base.add(cap)) };
        self.cur.set(cur);
        self.stop.set(stop);
        self.end.set(match open {
            true => stop,
            false => core::ptr::null_mut(),
        });
    }

    /// **Whether the window is open**, with or without memory.
    pub fn is_open(&self) -> bool {
        !self.end.get().is_null()
    }

    /// **The window closed**: [`Window::put`] takes nothing until
    /// [`Window::open`]; [`Window::put_in`] still does.
    #[inline]
    pub fn close(&self) {
        self.end.set(core::ptr::null_mut());
    }

    /// **The window open**; with no memory it still takes nothing.
    #[inline]
    pub fn open(&self) {
        self.end.set(self.stop.get());
    }

    /// **How much of the memory is written**; 0 with none held.
    #[inline]
    pub fn used(&self) -> usize {
        self.cur.get().addr() - self.base.get().addr()
    }

    /// **`data` appended, open or closed**, and `true`, where the window
    /// holds memory with room for it; else nothing is written and `false`.
    /// Unlike [`Window::put`], a piece may fill the room to its end.
    #[inline(always)]
    pub fn put_in(&self, data: &[u8]) -> bool {
        let cur = self.cur.get();
        // `cur <= stop` (the invariant), so this does not wrap; with no
        // memory both are one dangling pointer and only an empty piece
        // passes, which writes nothing.
        if data.len() > self.stop.get().addr() - cur.addr() {
            return false;
        }
        // The new end first and the copy last, so nothing is kept across
        // the copy's call.
        self.cur.set(cur.wrapping_add(data.len()));
        // SAFETY: `cur + data.len() <= stop`: the bytes lie in the allocation
        // this window owns (the invariant), which nobody else can reach, so
        // it does not overlap `data`; an empty piece copies nothing, to a
        // dangling pointer where the window holds no memory.
        unsafe {
            core::ptr::copy_nonoverlapping(data.as_ptr(), cur, data.len());
        }
        true
    }

    /// **The bytes written, handed to `out` and then gone**: the memory is
    /// taken for the call and given back empty, open or closed as before, so
    /// whatever `out` does with the window meanwhile is sound.
    #[inline]
    pub fn emptied<R>(&self, out: impl FnOnce(&[u8]) -> R) -> R {
        let open = self.is_open();
        let (mem, used) = self.take();
        let result = out(&mem[..used]);
        self.give(mem, 0, open);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{Gate, Window};

    static OPEN: Gate = Gate::new(0);
    use alloc::vec;

    #[test]
    fn an_emptied_window_hands_out_its_text_and_keeps_its_room() {
        let window = Window::new();
        window.give(vec![0; 8], 0, true);
        assert!(window.put(b"abc", true, &OPEN));
        assert_eq!(window.emptied(<[u8]>::to_vec), b"abc\n");
        assert!(window.is_open());
        assert!(window.put(b"defgh", true, &OPEN));
        // Memory given back inside the call is dropped for the window's own.
        let inner = window.emptied(|text| {
            window.give(vec![0; 4], 0, true);
            text.to_vec()
        });
        assert_eq!(inner, b"defgh\n");
        let (mem, used) = window.take();
        assert_eq!((mem.len(), used), (8, 0));
        // A closed window stays closed.
        window.give(mem, 2, false);
        assert_eq!(window.emptied(<[u8]>::to_vec), b"de");
        assert!(!window.is_open());
        drop(window.take());
    }

    #[test]
    fn a_closed_or_empty_window_takes_nothing() {
        let window = Window::new();
        assert!(!window.put(b"", false, &OPEN));
        assert!(!window.put(b"x", true, &OPEN));
        let (mem, used) = window.take();
        assert!(mem.is_empty());
        assert_eq!(used, 0);
        window.give(vec![0; 8], 0, false);
        assert!(!window.put(b"", false, &OPEN));
        let (mem, used) = window.take();
        assert_eq!((mem.len(), used), (8, 0));
        assert!(window.taken().is_none());
    }

    #[test]
    fn puts_fill_the_room_and_stop_short_of_its_end() {
        let window = Window::new();
        window.give(vec![0; 8], 0, true);
        assert!(window.put(b"abc", true, &OPEN));
        assert!(window.put(b"de", false, &OPEN));
        // Two bytes left: a piece of two does not go in, one does.
        assert!(!window.put(b"fg", false, &OPEN));
        assert!(!window.put(b"f", true, &OPEN));
        assert!(window.put(b"f", false, &OPEN));
        // One byte left: an empty piece still goes in, one byte does not.
        assert!(window.put(b"", false, &OPEN));
        assert!(!window.put(b"g", false, &OPEN));
        let (mem, used) = window.take();
        assert_eq!(&mem[..used], b"abc\ndef");
        assert!(!window.put(b"", false, &OPEN));
    }

    #[test]
    fn memory_given_back_keeps_its_text_and_grows() {
        let window = Window::new();
        window.give(vec![0; 4], 0, true);
        assert!(window.put(b"ab", false, &OPEN));
        let (mut mem, used) = window.take();
        mem.resize(64, 0);
        window.give(mem, used, true);
        assert!(window.put(b"cdefgh", true, &OPEN));
        window.give(vec![0; 4], 9, true);
        let (mem, used) = window.take();
        assert_eq!((mem.len(), used), (4, 4));
    }

    #[test]
    fn the_room_reaches_into_the_spare_capacity() {
        let window = Window::new();
        let mut mem = alloc::vec::Vec::with_capacity(8);
        mem.extend_from_slice(b"ab");
        window.give(mem, 1, true);
        assert!(window.put(b"cdef", true, &OPEN));
        let (mem, used) = window.take();
        assert_eq!((&mem[..], used), (&b"acdef\n"[..], 6));
        // What was written and emptied stays initialized.
        window.give(mem, 0, true);
        assert!(window.put(b"x", false, &OPEN));
        let (mem, used) = window.take();
        assert_eq!((&mem[..], used), (&b"xcdef\n"[..], 1));
        assert!(mem.capacity() >= 8);
    }

    #[test]
    fn a_closed_window_still_takes_puts_in_up_to_its_end() {
        let window = Window::new();
        // With no memory only an empty piece goes in, and an open window
        // takes nothing.
        assert!(window.put_in(b""));
        assert!(!window.put_in(b"a"));
        assert_eq!(window.used(), 0);
        window.open();
        assert!(!window.put(b"", false, &OPEN));
        assert!(window.taken().is_none());
        window.give(vec![0; 8], 0, true);
        assert!(window.put(b"ab", false, &OPEN));
        window.close();
        assert!(!window.is_open());
        assert!(!window.put(b"c", false, &OPEN));
        assert!(window.put_in(b"cdef"));
        assert!(!window.put_in(b"ghi"));
        assert!(window.put_in(b"gh"));
        assert_eq!(window.used(), 8);
        assert!(window.put_in(b""));
        assert!(!window.put_in(b"i"));
        window.open();
        assert!(window.is_open());
        assert!(!window.put(b"", false, &OPEN));
        let (mem, used) = window.take();
        assert_eq!(&mem[..used], b"abcdefgh");
        assert!(!window.put_in(b"a"));
        window.open();
        assert!(!window.put(b"", false, &OPEN));
    }

    #[test]
    fn a_closed_gate_shuts_every_window_and_keeps_its_state() {
        let gate = Gate::new(2);
        let window = Window::new();
        window.give(vec![0; 64], 0, true);
        assert!(window.is_open());
        assert!(!window.put(b"x", false, &gate));
        assert_eq!(gate.get(), 2);
        gate.set_if(1, 0);
        assert_eq!(gate.get(), 2);
        gate.set_if(2, 0);
        assert_eq!(gate.get(), 0);
        assert!(window.put(b"x", false, &gate));
        gate.set(1);
        assert!(!window.put(b"y", false, &gate));
        let (mem, used) = window.take();
        assert_eq!(&mem[..used], b"x");
        assert!(!window.is_open());
    }
}
