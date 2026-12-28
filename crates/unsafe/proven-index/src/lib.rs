//! **An element of a slice read or written without the bounds check**, at a
//! position the caller has proved is inside, and **a whole-number `+`, `-`,
//! `*`, shift or negation without its check**, where the caller has proved it
//! stays inside its type, and **an append into room the list already has**,
//! without its growth path, where the caller has proved the room is there.
//!
//! The caller is the Nikaia compiler's generated code, at an index its
//! `--checks=proven-bounds-checks` pass proved: by a loop over the
//! list's own length whose body cannot change that length, or by a
//! certificate of the solver that its checker accepted (ADR-prover-checks-v2). Everywhere
//! else the generated code indexes with the check.
//!
//! Every `unsafe` in this crate, and the argument for it, is listed in
//! `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

/// **A debug build's check of the caller's proof**, with its message; under
/// `cargo kani` the check alone (#2724): the message's number formatting
/// ran CBMC out of memory on a three-line loop over `read` or `add`, and
/// Kani names the failed check by its place.
macro_rules! proved {
    ($holds:expr, $($message:tt)+) => {
        #[cfg(not(kani))]
        debug_assert!($holds, $($message)+);
        #[cfg(kani)]
        debug_assert!($holds);
    };
}

extern crate alloc;

use alloc::vec::Vec;

/// The element at `at`.
///
/// # Safety
///
/// `at < items.len()`. A debug build checks it.
#[inline(always)]
pub unsafe fn read<T>(items: &[T], at: usize) -> &T {
    proved!(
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
    proved!(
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
    proved!(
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
    proved!(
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
    proved!(
        at <= items.len() && N <= items.len() - at,
        "a proved word is outside: {N} from {at} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees the `N` elements from `at` are inside.
    // Told so, the optimiser drops the checks of the cut and of its length
    // below; a pointer cast here instead kept a word loop's length in two
    // registers, two moves more per word (winnow-grammar's `run_not` in
    // `packages/parser-generator/runtime/ascii.nika`, 6.8 % over its Rust, #3933).
    unsafe { core::hint::assert_unchecked(at <= items.len() && N <= items.len() - at) };
    match items[at..at + N].try_into() {
        Ok(run) => run,
        Err(_) => unreachable!("a cut of `N` elements is `N` long"),
    }
}

/// The `N` elements from `at` for a vector's load (ADR-377 D3):
/// `simd::load_proven(lanes::<u8, 16>(ctrl, at))`, the map table's group.
///
/// # Safety
///
/// `at <= items.len()` and `N <= items.len() - at`. A debug build checks it.
#[inline(always)]
pub unsafe fn lanes<T, const N: usize>(items: &[T], at: usize) -> &[T; N] {
    proved!(
        at <= items.len() && N <= items.len() - at,
        "a proved vector is outside: {N} from {at} of {}",
        items.len()
    );
    // SAFETY: the caller guarantees the `N` elements from `at` are inside,
    // and `[T; N]` has the layout of `N` consecutive `T`. A pointer cast, not
    // `array`'s checked cut: in the map table's probe loop the cut's checks
    // did not fold and cost 14 % on knuc (#4175); a word loop wants the cut
    // (#3933), so the two reads are two functions.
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
    proved!(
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
    proved!(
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
    proved!(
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
/// (ADR-prover-checks-v2 D13): Rust's `Vec`, and every list type that holds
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
/// proved the list has room for it (ADR-prover-checks-v2 D13): the value is
/// written into the spare room first, and the length grows over it only
/// then, so the length never counts a slot that was not written.
///
/// # Safety
///
/// `items.length() < items.room()`. A debug build checks it.
#[inline(always)]
pub unsafe fn push<T, L: Room<T>>(items: &mut L, value: T) {
    let len = items.length();
    proved!(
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
/// room for all of it (ADR-prover-checks-v2 D13): the items are copied into
/// the spare room first, and the length grows by exactly as many only then.
///
/// # Safety
///
/// `more.len() <= items.room() - items.length()`. A debug build checks it.
#[inline(always)]
pub unsafe fn extend<T: Copy, L: Room<T>>(items: &mut L, more: &[T]) {
    let len = items.length();
    proved!(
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
/// (ADR-prover-checks-v2 D10): the operations [`add`], [`sub`] and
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
            }
        )*
    };
}

signed!(i8, i16, i32, i64, i128, isize);

#[inline(always)]
unsafe fn operation<T: Whole>(a: T, b: T, op: u8, written: &str) -> T {
    // Under `cargo kani` the check is Kani's own, of `unchecked_add` and its
    // twins: `checked_add` beside it ran CBMC out of memory on a loop (#2724).
    #[cfg(not(kani))]
    debug_assert!(
        a.checked(b, op),
        "a proved operation overflows: {a:?} {written} {b:?}"
    );
    #[cfg(kani)]
    let _ = written;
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
    proved!(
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
    proved!(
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
    proved!(a.negates(), "a proved negation overflows: -({a:?})");
    // SAFETY: the caller guarantees `a` is not the least value.
    unsafe { a.unchecked_negation() }
}

/// Kani's bounded proofs of every operation (`cargo kani`, #2554).
#[cfg(kani)]
mod proofs;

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
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a proved index is outside")]
    fn a_debug_build_catches_a_wrong_proof() {
        let items = [1, 2];
        // SAFETY: deliberately broken; the debug assertion stops it first.
        let _ = unsafe { read(&items, 2) };
    }
}
