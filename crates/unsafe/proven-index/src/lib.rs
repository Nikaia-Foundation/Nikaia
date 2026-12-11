//! **An element of a slice read or written without the bounds check**, at a
//! position the caller has proved is inside, and **a whole-number `+`, `-`,
//! `*`, shift or negation without its check**, where the caller has proved it
//! stays inside its type, and **an append into room the list already has**,
//! without its growth path, where the caller has proved the room is there.
//!
//! The caller is the Nikaia compiler's generated code, at an index its
//! `--optimization=remove-bounds-checks` pass proved: by a loop over the
//! list's own length whose body cannot change that length, or by a
//! certificate of the solver that its checker accepted (ADR-prover-checks-v1). Everywhere
//! else the generated code indexes with the check. At `off` it calls the
//! safe twin of each operation in [`checked`] instead, which tests the claim
//! (ADR-prover-checks-v1 D14).
//!
//! Every `unsafe` in this crate, and the argument for it, is listed in
//! `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

extern crate alloc;

use alloc::vec::Vec;

/// The element at `at`.
///
/// # Safety
///
/// `at < items.len()`. A debug build checks it.
#[inline(always)]
pub unsafe fn read<T>(items: &[T], at: usize) -> &T {
    debug_assert!(
        at < items.len(),
        "a proved index is outside: {at} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees `at < items.len()`.
    unsafe { items.get_unchecked(at) }
}

/// The run from `start` up to `end`, `end` not included.
///
/// # Safety
///
/// `start <= end <= items.len()`. A debug build checks it.
#[inline(always)]
pub unsafe fn cut<T>(items: &[T], start: usize, end: usize) -> &[T] {
    debug_assert!(
        start <= end && end <= items.len(),
        "a proved cut is outside: {start}..{end} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees `start <= end <= items.len()`.
    unsafe { items.get_unchecked(start..end) }
}

/// The text from byte `start` up to byte `end`, `end` not included: a cut of
/// a text at two of its own positions (ADR-text-positions-v3 D8).
///
/// # Safety
///
/// `start <= end <= text.len()`, and both are boundaries between two scalars
/// of `text` or at either end. A debug build checks it.
#[inline(always)]
pub unsafe fn text_cut(text: &str, start: usize, end: usize) -> &str {
    debug_assert!(
        start <= end && text.is_char_boundary(start) && text.is_char_boundary(end),
        "a proved cut of a text is not at its boundaries: {start}..{end} of {}",
        text.len()
    );
    // SAFETY: the caller guarantees `start <= end <= text.len()`, both on a
    // boundary of `text`.
    unsafe { text.get_unchecked(start..end) }
}

/// The text from byte `start` on: a cut of a text after one of its own
/// positions (ADR-text-positions-v3 D8).
///
/// # Safety
///
/// `start <= text.len()`, and it is a boundary between two scalars of `text`
/// or at either end. A debug build checks it.
#[inline(always)]
pub unsafe fn text_from(text: &str, start: usize) -> &str {
    debug_assert!(
        text.is_char_boundary(start),
        "a proved cut of a text is not at its boundaries: {start}.. of {}",
        text.len()
    );
    // SAFETY: the caller guarantees `start` is a boundary of `text`.
    unsafe { text.get_unchecked(start..) }
}

/// The `N` elements from `at`, as an array: a word read of bytes (ADR-320
/// D12) is `u64::from_le_bytes(*array::<u8, 8>(bytes, at))`.
///
/// # Safety
///
/// `at <= items.len()` and `N <= items.len() - at`. A debug build checks it.
#[inline(always)]
pub unsafe fn array<T, const N: usize>(items: &[T], at: usize) -> &[T; N] {
    debug_assert!(
        at <= items.len() && N <= items.len() - at,
        "a proved word is outside: {N} from {at} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees the `N` elements from `at` are inside,
    // and `[T; N]` has the layout of `N` consecutive `T`.
    unsafe { &*items.as_ptr().add(at).cast::<[T; N]>() }
}

/// The `N` elements from `at`, as an array to change in place: a vector's
/// store (ADR-377 D14) is `simd::store_proven(array_mut::<u8, 16>(b, at), v)`.
///
/// # Safety
///
/// `at <= items.len()` and `N <= items.len() - at`. A debug build checks it.
#[inline(always)]
pub unsafe fn array_mut<T, const N: usize>(items: &mut [T], at: usize) -> &mut [T; N] {
    debug_assert!(
        at <= items.len() && N <= items.len() - at,
        "a proved store is outside: {N} from {at} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees the `N` elements from `at` are inside,
    // `items` is borrowed `mut`, and `[T; N]` has the layout of `N`
    // consecutive `T`.
    unsafe { &mut *items.as_mut_ptr().add(at).cast::<[T; N]>() }
}

/// The element at `at`, to change in place.
///
/// # Safety
///
/// `at < items.len()`. A debug build checks it.
#[inline(always)]
pub unsafe fn slot<T>(items: &mut [T], at: usize) -> &mut T {
    debug_assert!(
        at < items.len(),
        "a proved index is outside: {at} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees `at < items.len()`.
    unsafe { items.get_unchecked_mut(at) }
}

/// `value` stored at `at`; the element it replaces is dropped.
///
/// # Safety
///
/// `at < items.len()`. A debug build checks it.
#[inline(always)]
pub unsafe fn write<T>(items: &mut [T], at: usize, value: T) {
    // SAFETY: the caller's guarantee is `slot`'s.
    unsafe { *slot(items, at) = value }
}

/// `items` copied over the run from `start` up to `end`, `end` not
/// included: `xs[a..<b] = src` (ADR-collections-v4 D44) at a cut and a
/// length the caller proved.
///
/// # Safety
///
/// `start <= end <= into.len()` and `items.len() == end - start`. A debug
/// build checks it.
#[inline(always)]
pub unsafe fn copy<T: Copy>(into: &mut [T], start: usize, end: usize, items: &[T]) {
    debug_assert!(
        start <= end && end <= into.len() && items.len() == end - start,
        "a proved copy is outside: {} items into {start}..{end} of {}",
        items.len(),
        into.len()
    );
    // SAFETY: the caller guarantees the run `start..end` lies inside `into`
    // and is as long as `items`; `into` is borrowed `mut` and `items` shared,
    // so the two do not overlap.
    unsafe {
        core::ptr::copy_nonoverlapping(items.as_ptr(), into.as_mut_ptr().add(start), end - start)
    }
}

/// **A list with room ahead**, as [`push`] and [`extend`] append into it
/// (ADR-prover-checks-v1 D13): Rust's `Vec`, and every list type that holds
/// one (`task-block`'s `List`, which implements it beside its own growth).
///
/// # Safety
///
/// An implementer guarantees what `Vec` guarantees: `length() <= room()`;
/// `start()` is the address of an allocation with room for `room()` items,
/// the first `length()` of them initialised and the list's; `set_length(n)`
/// makes the first `n` the list's, as `Vec::set_len` does.
pub unsafe trait Room<T> {
    /// How many items the list holds.
    fn length(&self) -> usize;
    /// How many it has room for.
    fn room(&self) -> usize;
    /// Its first slot's address.
    fn start(&mut self) -> *mut T;
    /// Make the first `length` slots the list's.
    ///
    /// # Safety
    ///
    /// As `Vec::set_len`: `length <= room()`, and the first `length` slots
    /// are initialised.
    unsafe fn set_length(&mut self, length: usize);
}

// SAFETY: each method is `Vec`'s own.
unsafe impl<T> Room<T> for Vec<T> {
    #[inline(always)]
    fn length(&self) -> usize {
        self.len()
    }

    #[inline(always)]
    fn room(&self) -> usize {
        self.capacity()
    }

    #[inline(always)]
    fn start(&mut self) -> *mut T {
        self.as_mut_ptr()
    }

    #[inline(always)]
    unsafe fn set_length(&mut self, length: usize) {
        // SAFETY: the caller's guarantee is `set_len`'s.
        unsafe { self.set_len(length) }
    }
}

/// `value` appended to `items` without the growth path, where the caller
/// proved the list has room for it (ADR-prover-checks-v1 D13): the value is
/// written into the spare room first, and the length grows over it only
/// then, so the length never counts a slot that was not written.
///
/// # Safety
///
/// `items.length() < items.room()`. A debug build checks it.
#[inline(always)]
pub unsafe fn push<T, L: Room<T>>(items: &mut L, value: T) {
    let len = items.length();
    debug_assert!(
        len < items.room(),
        "a proved append is past the room: 1 onto {len} of {}",
        items.room()
    );
    // SAFETY: the caller guarantees room for one more item, so slot `len`
    // lies inside the allocation (`Room`'s guarantee) and holds no item; it
    // is written before the length counts it, so nothing is dropped, leaked
    // or readable unwritten.
    unsafe {
        items.start().add(len).write(value);
        items.set_length(len + 1);
    }
}

/// `more` appended to `items` without the growth path, as
/// `extend_from_slice` appends it, where the caller proved the list has
/// room for all of it (ADR-prover-checks-v1 D13): the items are copied into
/// the spare room first, and the length grows by exactly as many only then.
///
/// # Safety
///
/// `more.len() <= items.room() - items.length()`. A debug build checks it.
#[inline(always)]
pub unsafe fn extend<T: Copy, L: Room<T>>(items: &mut L, more: &[T]) {
    let len = items.length();
    debug_assert!(
        more.len() <= items.room() - len,
        "a proved append is past the room: {} onto {len} of {}",
        more.len(),
        items.room()
    );
    // SAFETY: the caller guarantees the `more.len()` slots from `len` lie
    // inside the allocation (`Room`'s guarantee); `items` is borrowed `mut`
    // and `more` shared, so the two do not overlap; the slots are written
    // before the length counts them, and `T: Copy` has nothing to drop.
    unsafe {
        core::ptr::copy_nonoverlapping(more.as_ptr(), items.start().add(len), more.len());
        items.set_length(len + more.len());
    }
}

/// **A whole number whose `+`, `-` and `*` a proof keeps inside its type**
/// (ADR-prover-checks-v1 D10): the operations [`add`], [`sub`] and
/// [`mul`] take.
pub trait Whole: Copy + core::fmt::Debug {
    #[doc(hidden)]
    fn checked(self, other: Self, op: u8) -> bool;
    /// # Safety
    ///
    /// The operation does not overflow.
    #[doc(hidden)]
    unsafe fn unchecked(self, other: Self, op: u8) -> Self;
    #[doc(hidden)]
    const BITS: u32;
    /// # Safety
    ///
    /// `k` is below `Self::BITS`.
    #[doc(hidden)]
    unsafe fn unchecked_shift(self, k: u32, left: bool) -> Self;
    /// The operation, or `None` where it overflows.
    #[doc(hidden)]
    fn attempt(self, other: Self, op: u8) -> Option<Self>;
    /// The shift with its count taken modulo the width.
    #[doc(hidden)]
    fn wrapping_shift(self, k: u32, left: bool) -> Self;
}

/// **A signed whole number whose negation a proof keeps inside its type**:
/// what [`neg`] takes.
pub trait Signed: Whole {
    #[doc(hidden)]
    fn negates(self) -> bool;
    /// # Safety
    ///
    /// `self` is not the type's least value.
    #[doc(hidden)]
    unsafe fn unchecked_negation(self) -> Self;
    /// `-self`, or `None` where `self` is the least value.
    #[doc(hidden)]
    fn negated(self) -> Option<Self>;
}

macro_rules! whole {
    ($($t:ty),*) => {
        $(
            impl Whole for $t {
                #[inline(always)]
                fn checked(self, other: Self, op: u8) -> bool {
                    match op {
                        0 => self.checked_add(other).is_some(),
                        1 => self.checked_sub(other).is_some(),
                        _ => self.checked_mul(other).is_some(),
                    }
                }
                #[inline(always)]
                unsafe fn unchecked(self, other: Self, op: u8) -> Self {
                    // SAFETY: the caller guarantees the operation does not
                    // overflow.
                    unsafe {
                        match op {
                            0 => self.unchecked_add(other),
                            1 => self.unchecked_sub(other),
                            _ => self.unchecked_mul(other),
                        }
                    }
                }
                const BITS: u32 = <$t>::BITS;
                #[inline(always)]
                unsafe fn unchecked_shift(self, k: u32, left: bool) -> Self {
                    // SAFETY: the caller guarantees `k < Self::BITS`; told
                    // so, the optimiser drops the mask `wrapping_sh*` puts on
                    // the count (`unchecked_sh*` is newer than Rust 1.88).
                    unsafe { core::hint::assert_unchecked(k < Self::BITS) };
                    self.wrapping_shift(k, left)
                }
                #[inline(always)]
                fn attempt(self, other: Self, op: u8) -> Option<Self> {
                    match op {
                        0 => self.checked_add(other),
                        1 => self.checked_sub(other),
                        _ => self.checked_mul(other),
                    }
                }
                #[inline(always)]
                fn wrapping_shift(self, k: u32, left: bool) -> Self {
                    if left {
                        self.wrapping_shl(k)
                    } else {
                        self.wrapping_shr(k)
                    }
                }
            }
        )*
    };
}

whole!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

macro_rules! signed {
    ($($t:ty),*) => {
        $(
            impl Signed for $t {
                #[inline(always)]
                fn negates(self) -> bool {
                    self.checked_neg().is_some()
                }
                #[inline(always)]
                unsafe fn unchecked_negation(self) -> Self {
                    // SAFETY: the caller guarantees `self` is not the least
                    // value, so `0 - self` does not overflow.
                    unsafe { (0 as $t).unchecked_sub(self) }
                }
                #[inline(always)]
                fn negated(self) -> Option<Self> {
                    self.checked_neg()
                }
            }
        )*
    };
}

signed!(i8, i16, i32, i64, i128, isize);

#[inline(always)]
unsafe fn operation<T: Whole>(a: T, b: T, op: u8, written: &str) -> T {
    debug_assert!(
        a.checked(b, op),
        "a proved operation overflows: {a:?} {written} {b:?}"
    );
    // SAFETY: the caller guarantees the operation does not overflow.
    unsafe { a.unchecked(b, op) }
}

/// `a + b`, proved to stay inside `T`.
///
/// # Safety
///
/// `a + b` does not overflow `T`. A debug build checks it.
#[inline(always)]
pub unsafe fn add<T: Whole>(a: T, b: T) -> T {
    // SAFETY: the caller's guarantee.
    unsafe { operation(a, b, 0, "+") }
}

/// `a - b`, proved to stay inside `T`.
///
/// # Safety
///
/// `a - b` does not overflow `T`. A debug build checks it.
#[inline(always)]
pub unsafe fn sub<T: Whole>(a: T, b: T) -> T {
    // SAFETY: the caller's guarantee.
    unsafe { operation(a, b, 1, "-") }
}

/// `a * b`, proved to stay inside `T`.
///
/// # Safety
///
/// `a * b` does not overflow `T`. A debug build checks it.
#[inline(always)]
pub unsafe fn mul<T: Whole>(a: T, b: T) -> T {
    // SAFETY: the caller's guarantee.
    unsafe { operation(a, b, 2, "*") }
}

/// `a << k`, `k` proved below `T`'s width.
///
/// # Safety
///
/// `k < T::BITS`. A debug build checks it.
#[inline(always)]
pub unsafe fn shl<T: Whole>(a: T, k: u32) -> T {
    debug_assert!(
        k < T::BITS,
        "a proved shift counts past the width: {a:?} << {k}"
    );
    // SAFETY: the caller guarantees `k < T::BITS`.
    unsafe { a.unchecked_shift(k, true) }
}

/// `a >> k`, `k` proved below `T`'s width.
///
/// # Safety
///
/// `k < T::BITS`. A debug build checks it.
#[inline(always)]
pub unsafe fn shr<T: Whole>(a: T, k: u32) -> T {
    debug_assert!(
        k < T::BITS,
        "a proved shift counts past the width: {a:?} >> {k}"
    );
    // SAFETY: the caller guarantees `k < T::BITS`.
    unsafe { a.unchecked_shift(k, false) }
}

/// `-a`, `a` proved not to be `T`'s least value.
///
/// # Safety
///
/// `a` is not `T::MIN`. A debug build checks it.
#[inline(always)]
pub unsafe fn neg<T: Signed>(a: T) -> T {
    debug_assert!(a.negates(), "a proved negation overflows: -({a:?})");
    // SAFETY: the caller guarantees `a` is not the least value.
    unsafe { a.unchecked_negation() }
}

/// **Each operation above with its claim tested** (ADR-prover-checks-v1
/// D14): what the code the compiler generates at `remove-bounds-checks:off`
/// and `remove-overflow-checks:off` calls where the walk proved a check,
/// with the arguments of the `unsafe` form and no `unsafe`. Each tests what
/// its twin's `# Safety` states, as the language's own check would, and
/// does the operation; where the claim does not hold the proof was wrong,
/// and it stops the program with a message that names the proof and the
/// compiler as at fault. `#[track_caller]` hands the panic the generated
/// line, which the program's hook turns into the `.nika` line (Part III A.2).
pub mod checked {
    use super::{Room, Signed, Whole};
    use core::any::type_name;
    use core::fmt::Arguments;

    // Each failure is a cold function of its own that takes the values, not
    // a `format_args!` the twin builds: a value whose address the message
    // takes stays in memory on the twin's hot path too, and that cost the
    // safe build of `benches/brc` a third more instructions (#3555).

    /// The program stops: a proof was wrong (ADR-prover-checks-v1 D14).
    #[cold]
    #[inline(never)]
    #[track_caller]
    fn wrong(what: Arguments<'_>, values: Arguments<'_>) -> ! {
        panic!(
            "the compiler proved this {what} and it does not hold: {values} (a defect of the compiler, not of the program)"
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn index_fails(at: usize, len: usize) -> ! {
        wrong(
            format_args!("index inside the list"),
            format_args!("{at} of {len}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn cut_fails(start: usize, end: usize, len: usize) -> ! {
        wrong(
            format_args!("cut inside the list"),
            format_args!("{start}..{end} of {len}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn text_cut_fails(start: usize, end: usize, len: usize) -> ! {
        wrong(
            format_args!("cut at the text's boundaries"),
            format_args!("{start}..{end} of {len}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn text_from_fails(start: usize, len: usize) -> ! {
        wrong(
            format_args!("cut at the text's boundaries"),
            format_args!("{start}.. of {len}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn word_fails(n: usize, at: usize, len: usize) -> ! {
        wrong(
            format_args!("word inside the list"),
            format_args!("{n} from {at} of {len}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn copy_fails(n: usize, start: usize, end: usize, len: usize) -> ! {
        wrong(
            format_args!("copy inside the list"),
            format_args!("{n} items into {start}..{end} of {len}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn room_fails(n: usize, len: usize, room: usize) -> ! {
        wrong(
            format_args!("append inside the list's room"),
            format_args!("{n} onto {len} of {room}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn operation_fails<T: Whole>(a: T, b: T, op: u8) -> ! {
        let (what, written) = match op {
            0 => ("sum", "+"),
            1 => ("difference", "-"),
            _ => ("product", "*"),
        };
        wrong(
            format_args!("{what} inside {}", type_name::<T>()),
            format_args!("{a:?} {written} {b:?}"),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn shift_fails<T: Whole>(a: T, k: u32, left: bool) -> ! {
        wrong(
            format_args!("shift inside the width of {}", type_name::<T>()),
            format_args!("{a:?} {} {k}", if left { "<<" } else { ">>" }),
        )
    }

    #[cold]
    #[inline(never)]
    #[track_caller]
    fn negation_fails<T: Signed>(a: T) -> ! {
        wrong(
            format_args!("negation inside {}", type_name::<T>()),
            format_args!("-({a:?})"),
        )
    }

    /// [`super::read`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn read<T>(items: &[T], at: usize) -> &T {
        if at >= items.len() {
            index_fails(at, items.len())
        }
        &items[at]
    }

    /// [`super::cut`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn cut<T>(items: &[T], start: usize, end: usize) -> &[T] {
        if start > end || end > items.len() {
            cut_fails(start, end, items.len())
        }
        &items[start..end]
    }

    /// [`super::text_cut`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn text_cut(text: &str, start: usize, end: usize) -> &str {
        match text.get(start..end) {
            Some(run) => run,
            None => text_cut_fails(start, end, text.len()),
        }
    }

    /// [`super::text_from`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn text_from(text: &str, start: usize) -> &str {
        match text.get(start..) {
            Some(run) => run,
            None => text_from_fails(start, text.len()),
        }
    }

    /// [`super::array`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn array<T, const N: usize>(items: &[T], at: usize) -> &[T; N] {
        if at > items.len() || N > items.len() - at {
            word_fails(N, at, items.len())
        }
        match items[at..].first_chunk::<N>() {
            Some(word) => word,
            None => word_fails(N, at, items.len()),
        }
    }

    /// [`super::array_mut`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn array_mut<T, const N: usize>(items: &mut [T], at: usize) -> &mut [T; N] {
        let len = items.len();
        if at > len || N > len - at {
            word_fails(N, at, len)
        }
        match items[at..].first_chunk_mut::<N>() {
            Some(word) => word,
            None => word_fails(N, at, len),
        }
    }

    /// [`super::slot`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn slot<T>(items: &mut [T], at: usize) -> &mut T {
        if at >= items.len() {
            index_fails(at, items.len())
        }
        &mut items[at]
    }

    /// [`super::write`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn write<T>(items: &mut [T], at: usize, value: T) {
        *slot(items, at) = value;
    }

    /// [`super::copy`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn copy<T: Copy>(into: &mut [T], start: usize, end: usize, items: &[T]) {
        if start > end || end > into.len() || items.len() != end - start {
            copy_fails(items.len(), start, end, into.len())
        }
        into[start..end].copy_from_slice(items);
    }

    /// [`super::push`], tested: the room, then the append.
    #[inline(always)]
    #[track_caller]
    pub fn push<T, L: Room<T>>(items: &mut L, value: T) {
        let len = items.length();
        let room = items.room();
        if len >= room {
            room_fails(1, len, room)
        }
        // SAFETY: `len < room` was tested just above.
        unsafe { super::push(items, value) }
    }

    /// [`super::extend`], tested: the room, then the append.
    #[inline(always)]
    #[track_caller]
    pub fn extend<T: Copy, L: Room<T>>(items: &mut L, more: &[T]) {
        let len = items.length();
        let room = items.room();
        if more.len() > room - len {
            room_fails(more.len(), len, room)
        }
        // SAFETY: `more.len() <= room - len` was tested just above.
        unsafe { super::extend(items, more) }
    }

    #[inline(always)]
    #[track_caller]
    fn operation<T: Whole>(a: T, b: T, op: u8) -> T {
        match a.attempt(b, op) {
            Some(value) => value,
            None => operation_fails(a, b, op),
        }
    }

    /// [`super::add`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn add<T: Whole>(a: T, b: T) -> T {
        operation(a, b, 0)
    }

    /// [`super::sub`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn sub<T: Whole>(a: T, b: T) -> T {
        operation(a, b, 1)
    }

    /// [`super::mul`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn mul<T: Whole>(a: T, b: T) -> T {
        operation(a, b, 2)
    }

    /// [`super::shl`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn shl<T: Whole>(a: T, k: u32) -> T {
        if k >= T::BITS {
            shift_fails(a, k, true)
        }
        a.wrapping_shift(k, true)
    }

    /// [`super::shr`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn shr<T: Whole>(a: T, k: u32) -> T {
        if k >= T::BITS {
            shift_fails(a, k, false)
        }
        a.wrapping_shift(k, false)
    }

    /// [`super::neg`], tested.
    #[inline(always)]
    #[track_caller]
    pub fn neg<T: Signed>(a: T) -> T {
        match a.negated() {
            Some(value) => value,
            None => negation_fails(a),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;
    use std::string::String;
    use std::vec;

    #[test]
    fn a_proved_operation_is_the_operation() {
        // SAFETY: none of these overflows.
        unsafe {
            assert_eq!(add::<i64>(i64::MAX - 3, 3), i64::MAX);
            assert_eq!(sub::<u8>(7, 7), 0);
            assert_eq!(mul::<i32>(-46341, 46340), -2147441940);
            assert_eq!(add::<usize>(1, 2), 3);
        }
    }

    #[test]
    fn a_proved_shift_and_negation_are_the_operations() {
        // SAFETY: each count is below the width, and no value is the least.
        unsafe {
            assert_eq!(shl::<u64>(1, 63), 1 << 63);
            assert_eq!(shr::<i32>(-8, 1), -4);
            assert_eq!(neg::<i64>(i64::MAX), -i64::MAX);
            assert_eq!(neg::<i8>(-127), 127);
        }
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved shift counts past the width: 1 << 64")]
    fn a_debug_build_catches_a_wrong_shift() {
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { shl::<u64>(1, 64) };
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved negation overflows: -(-128)")]
    fn a_debug_build_catches_a_wrong_negation() {
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { neg::<i8>(i8::MIN) };
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved operation overflows: 255 + 1")]
    fn a_debug_build_catches_a_wrong_operation() {
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { add::<u8>(255, 1) };
    }

    #[test]
    fn appends_into_the_room_it_has() {
        let mut items: Vec<u8> = Vec::with_capacity(6);
        // SAFETY: 0 + 1 <= 6, then 1 + 4 <= 6, then 5 + 1 <= 6.
        unsafe {
            push(&mut items, 1);
            extend(&mut items, &[2, 3, 4, 5]);
            push(&mut items, 6);
        }
        assert_eq!(items, [1, 2, 3, 4, 5, 6]);
        let mut texts: Vec<String> = Vec::with_capacity(1);
        // SAFETY: 0 + 1 <= 1; the item is dropped with the list.
        unsafe { push(&mut texts, String::from("one")) };
        assert_eq!(texts, ["one"]);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved append is past the room")]
    fn a_debug_build_catches_a_wrong_push() {
        let mut items: Vec<u8> = Vec::new();
        // SAFETY: deliberately broken; the debug assertion stops it first.
        unsafe { push(&mut items, 1) };
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved append is past the room")]
    fn a_debug_build_catches_a_wrong_extend() {
        let mut items: Vec<u8> = Vec::with_capacity(2);
        let room = items.capacity();
        // SAFETY: deliberately broken; the debug assertion stops it first.
        unsafe { extend(&mut items, &vec![0; room + 1]) };
    }

    #[test]
    fn reads_the_element_inside() {
        let items = vec![10, 20, 30];
        for at in 0..items.len() {
            // SAFETY: `at` runs over the length.
            assert_eq!(unsafe { *read(&items, at) }, items[at]);
        }
    }

    #[test]
    fn cuts_the_run_inside() {
        let items = vec![10, 20, 30, 40];
        // SAFETY: 1 <= 3 <= 4, and 4 <= 4 <= 4.
        assert_eq!(unsafe { cut(&items, 1, 3) }, &items[1..3]);
        assert!(unsafe { cut(&items, 4, 4) }.is_empty());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved cut is outside")]
    fn a_debug_build_catches_a_wrong_cut() {
        let items = [1, 2];
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { cut(&items, 1, 3) };
    }

    #[test]
    fn reads_the_array_inside() {
        let items = [1u8, 2, 3, 4, 5];
        // SAFETY: 1 + 4 <= 5.
        assert_eq!(unsafe { array::<u8, 4>(&items, 1) }, &[2, 3, 4, 5]);
        // SAFETY: 5 + 0 <= 5.
        assert!(unsafe { array::<u8, 0>(&items, 5) }.is_empty());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved word is outside")]
    fn a_debug_build_catches_a_wrong_array() {
        let items = [1u8, 2, 3];
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { array::<u8, 4>(&items, 0) };
    }

    #[test]
    fn writes_and_drops_the_element_it_replaces() {
        let mut items = vec![String::from("a"), String::from("b")];
        // SAFETY: 1 < 2.
        unsafe { write(&mut items, 1, String::from("c")) };
        assert_eq!(items, ["a", "c"]);
        // SAFETY: 0 < 2.
        unsafe { slot(&mut items, 0).push('!') };
        assert_eq!(items, ["a!", "c"]);
    }

    #[test]
    fn each_checked_twin_is_its_operation() {
        let mut items = vec![1u8, 2, 3, 4, 5];
        assert_eq!(*checked::read(&items, 4), 5);
        assert_eq!(checked::cut(&items, 1, 3), &[2, 3]);
        assert_eq!(checked::array::<u8, 2>(&items, 3), &[4, 5]);
        checked::array_mut::<u8, 2>(&mut items, 0)[1] = 9;
        checked::write(&mut items, 4, 7);
        *checked::slot(&mut items, 2) += 1;
        checked::copy(&mut items, 3, 5, &[8, 8]);
        assert_eq!(items, [1, 9, 4, 8, 8]);
        assert_eq!(checked::text_cut("héllo", 1, 3), "é");
        assert_eq!(checked::text_from("héllo", 3), "llo");
        let mut list: Vec<u8> = Vec::with_capacity(3);
        checked::push(&mut list, 1);
        checked::extend(&mut list, &[2, 3]);
        assert_eq!(list, [1, 2, 3]);
        assert_eq!(checked::add::<i64>(i64::MAX - 3, 3), i64::MAX);
        assert_eq!(checked::sub::<u8>(7, 7), 0);
        assert_eq!(checked::mul::<i32>(-46341, 46340), -2147441940);
        assert_eq!(checked::shl::<u64>(1, 63), 1 << 63);
        assert_eq!(checked::shr::<i32>(-8, 1), -4);
        assert_eq!(checked::neg::<i8>(-127), 127);
    }

    #[test]
    #[should_panic(
        expected = "the compiler proved this index inside the list and it does not hold: 3 of 3 (a defect of the compiler, not of the program)"
    )]
    fn a_checked_twin_names_a_wrong_index() {
        let _ = checked::read(&[1, 2, 3], 3);
    }

    #[test]
    #[should_panic(
        expected = "the compiler proved this sum inside u8 and it does not hold: 255 + 1 (a defect of the compiler, not of the program)"
    )]
    fn a_checked_twin_names_a_wrong_sum() {
        let _ = checked::add::<u8>(255, 1);
    }

    #[test]
    #[should_panic(expected = "the compiler proved this shift inside the width of u64")]
    fn a_checked_twin_names_a_wrong_shift() {
        let _ = checked::shl::<u64>(1, 64);
    }

    #[test]
    #[should_panic(expected = "the compiler proved this negation inside i8")]
    fn a_checked_twin_names_a_wrong_negation() {
        let _ = checked::neg::<i8>(i8::MIN);
    }

    #[test]
    #[should_panic(expected = "the compiler proved this append inside the list's room")]
    fn a_checked_twin_names_a_wrong_push() {
        let mut items: Vec<u8> = Vec::new();
        checked::push(&mut items, 1);
    }

    #[test]
    #[should_panic(expected = "the compiler proved this copy inside the list")]
    fn a_checked_twin_names_a_wrong_copy() {
        let mut items = [0u8; 3];
        checked::copy(&mut items, 1, 3, &[1]);
    }

    #[test]
    #[should_panic(expected = "the compiler proved this cut at the text's boundaries")]
    fn a_checked_twin_names_a_wrong_text_cut() {
        let _ = checked::text_cut("é", 0, 1);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved index is outside")]
    fn a_debug_build_catches_a_wrong_proof() {
        let items = [1, 2];
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { read(&items, 2) };
    }
}
