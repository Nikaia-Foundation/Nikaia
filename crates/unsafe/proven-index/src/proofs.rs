//! **Kani's bounded proofs of every operation** (#2554): under the stated
//! precondition, the unchecked index or arithmetic gives what the checked one
//! gives, and Kani finds no undefined behaviour on the way (an out-of-bounds
//! pointer, an `unchecked_*` that overflows, a false `assert_unchecked`).
//! The bounds of each harness are in `README.md`, *Kani's proofs*.

use super::*;
use alloc::vec::Vec;

/// The longest slice or text the index harnesses build.
const LONGEST: usize = 8;

/// A slice of any `LONGEST` or fewer bytes.
fn any_slice(items: &[u8; LONGEST]) -> &[u8] {
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    &items[..len]
}

#[kani::proof]
fn read_is_the_checked_index() {
    let items: [u8; LONGEST] = kani::any();
    let items = any_slice(&items);
    let at: usize = kani::any();
    kani::assume(at < items.len());
    // SAFETY: `at < items.len()`.
    let read = unsafe { read(items, at) };
    assert!(core::ptr::eq(read, &items[at]));
}

#[kani::proof]
fn cut_is_the_checked_cut() {
    let items: [u8; LONGEST] = kani::any();
    let items = any_slice(&items);
    let start: usize = kani::any();
    let end: usize = kani::any();
    kani::assume(start <= end && end <= items.len());
    // SAFETY: `start <= end <= items.len()`.
    let cut = unsafe { cut(items, start, end) };
    assert!(core::ptr::eq(cut, &items[start..end]));
}

#[kani::proof]
fn array_is_the_checked_run() {
    let items: [u8; LONGEST] = kani::any();
    let items = any_slice(&items);
    let at: usize = kani::any();
    kani::assume(at <= items.len() && 4 <= items.len() - at);
    // SAFETY: the 4 items from `at` are inside.
    let run = unsafe { array::<u8, 4>(items, at) };
    assert!(core::ptr::eq(run.as_slice(), &items[at..at + 4]));
}

#[kani::proof]
fn lanes_is_the_checked_run() {
    let items: [u8; LONGEST] = kani::any();
    let items = any_slice(&items);
    let at: usize = kani::any();
    kani::assume(at <= items.len() && 4 <= items.len() - at);
    // SAFETY: the 4 items from `at` are inside.
    let run = unsafe { lanes::<u8, 4>(items, at) };
    assert!(core::ptr::eq(run.as_slice(), &items[at..at + 4]));
}

#[kani::proof]
fn array_mut_is_the_checked_run() {
    let mut items: [u8; LONGEST] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    let items = &mut items[..len];
    let at: usize = kani::any();
    kani::assume(at <= items.len() && 4 <= items.len() - at);
    let checked: *const u8 = items[at..at + 4].as_ptr();
    // SAFETY: the 4 items from `at` are inside.
    let run = unsafe { array_mut::<u8, 4>(items, at) };
    assert!(core::ptr::eq(run.as_ptr(), checked));
    run[3] = 7;
    assert_eq!(items[at + 3], 7);
}

#[kani::proof]
fn slot_and_write_are_the_checked_store() {
    let mut items: [u8; LONGEST] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    let mut checked = items;
    let at: usize = kani::any();
    kani::assume(at < len);
    let value: u8 = kani::any();
    // SAFETY: `at < len`.
    unsafe { write(&mut items[..len], at, value) };
    checked[..len][at] = value;
    assert_eq!(items, checked);
    // SAFETY: `at < len`.
    let slot = unsafe { slot(&mut items[..len], at) };
    *slot = value.wrapping_add(1);
    assert_eq!(items[at], value.wrapping_add(1));
}

#[kani::proof]
fn copy_is_the_checked_copy() {
    let mut into: [u8; LONGEST] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    let from: [u8; LONGEST] = kani::any();
    let start: usize = kani::any();
    let end: usize = kani::any();
    kani::assume(start <= end && end <= len);
    let items = &from[..end - start];
    let mut checked = into;
    // SAFETY: `start <= end <= len` and `items.len() == end - start`.
    unsafe { copy(&mut into[..len], start, end, items) };
    checked[..len][start..end].copy_from_slice(items);
    assert_eq!(into, checked);
}

/// A text of any `LONGEST` or fewer bytes, which `from_utf8` accepted.
fn any_text(bytes: &[u8; LONGEST]) -> &str {
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    let text = core::str::from_utf8(&bytes[..len]);
    kani::assume(text.is_ok());
    text.unwrap()
}

#[kani::proof]
#[kani::unwind(10)]
fn text_cut_is_the_checked_cut() {
    let bytes: [u8; LONGEST] = kani::any();
    let text = any_text(&bytes);
    let start: usize = kani::any();
    let end: usize = kani::any();
    kani::assume(start <= end && text.is_char_boundary(start) && text.is_char_boundary(end));
    // SAFETY: both ends are boundaries of `text`, `start <= end`.
    let cut = unsafe { text_cut(text, start, end) };
    assert!(core::ptr::eq(cut, &text[start..end]));
}

#[kani::proof]
#[kani::unwind(10)]
fn text_from_is_the_checked_cut() {
    let bytes: [u8; LONGEST] = kani::any();
    let text = any_text(&bytes);
    let start: usize = kani::any();
    kani::assume(text.is_char_boundary(start));
    // SAFETY: `start` is a boundary of `text`.
    let cut = unsafe { text_from(text, start) };
    assert!(core::ptr::eq(cut, &text[start..]));
}

/// The most items the list harnesses hold.
const ROOM: usize = 4;

/// A list with room for `ROOM` items, holding any `ROOM` or fewer.
fn any_list() -> Vec<u8> {
    let mut items = Vec::with_capacity(ROOM);
    let len: usize = kani::any();
    kani::assume(len <= ROOM);
    for _ in 0..len {
        items.push(kani::any());
    }
    items
}

#[kani::proof]
#[kani::unwind(6)]
fn push_is_the_checked_push() {
    let mut items = any_list();
    kani::assume(items.len() < items.capacity());
    let mut checked = items.clone();
    let value: u8 = kani::any();
    // SAFETY: `items.len() < items.capacity()`.
    unsafe { push(&mut items, value) };
    checked.push(value);
    assert_eq!(items, checked);
}

#[kani::proof]
#[kani::unwind(6)]
fn extend_is_the_checked_extend() {
    let mut items = any_list();
    let more: [u8; ROOM] = kani::any();
    let count: usize = kani::any();
    kani::assume(count <= items.capacity() - items.len() && count <= ROOM);
    let more = &more[..count];
    let mut checked = items.clone();
    // SAFETY: `more.len() <= items.capacity() - items.len()`.
    unsafe { extend(&mut items, more) };
    checked.extend_from_slice(more);
    assert_eq!(items, checked);
}

/// One harness per operation and width: every pair of operands the checked
/// operation accepts, the unchecked one gives the same.
macro_rules! whole_proofs {
    ($($width:ident: $t:ty),*) => {
        $(
            mod $width {
                use crate::*;

                #[kani::proof]
                fn add_is_the_checked_add() {
                    let (a, b): ($t, $t) = (kani::any(), kani::any());
                    let checked = a.checked_add(b);
                    kani::assume(checked.is_some());
                    // SAFETY: `a + b` does not overflow.
                    assert_eq!(unsafe { add(a, b) }, checked.unwrap());
                }

                #[kani::proof]
                fn sub_is_the_checked_sub() {
                    let (a, b): ($t, $t) = (kani::any(), kani::any());
                    let checked = a.checked_sub(b);
                    kani::assume(checked.is_some());
                    // SAFETY: `a - b` does not overflow.
                    assert_eq!(unsafe { sub(a, b) }, checked.unwrap());
                }

                #[kani::proof]
                fn mul_is_the_checked_mul() {
                    let (a, b): ($t, $t) = (kani::any(), kani::any());
                    let checked = a.checked_mul(b);
                    kani::assume(checked.is_some());
                    // SAFETY: `a * b` does not overflow.
                    assert_eq!(unsafe { mul(a, b) }, checked.unwrap());
                }

                #[kani::proof]
                fn shl_is_the_checked_shl() {
                    let (a, k): ($t, u32) = (kani::any(), kani::any());
                    kani::assume(k < <$t>::BITS);
                    // SAFETY: `k < BITS`.
                    assert_eq!(unsafe { shl(a, k) }, a.checked_shl(k).unwrap());
                }

                #[kani::proof]
                fn shr_is_the_checked_shr() {
                    let (a, k): ($t, u32) = (kani::any(), kani::any());
                    kani::assume(k < <$t>::BITS);
                    // SAFETY: `k < BITS`.
                    assert_eq!(unsafe { shr(a, k) }, a.checked_shr(k).unwrap());
                }
            }
        )*
    };
}

whole_proofs!(
    i8s: i8, i16s: i16, i32s: i32, i64s: i64, i128s: i128, isizes: isize,
    u8s: u8, u16s: u16, u32s: u32, u64s: u64, u128s: u128, usizes: usize
);

/// One negation harness per signed width.
macro_rules! signed_proofs {
    ($($name:ident: $t:ty),*) => {
        $(
            #[kani::proof]
            fn $name() {
                let a: $t = kani::any();
                let checked = a.checked_neg();
                kani::assume(checked.is_some());
                // SAFETY: `a` is not the least value.
                assert_eq!(unsafe { neg(a) }, checked.unwrap());
            }
        )*
    };
}

signed_proofs!(
    neg_i8: i8, neg_i16: i16, neg_i32: i32, neg_i64: i64, neg_i128: i128, neg_isize: isize
);
