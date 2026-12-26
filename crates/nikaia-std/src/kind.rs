//! **The kind of a type, tested while the program runs and folded away**
//! ([ADR-type-kinds-v1](../../../docs/specification/adr/adr-type-kinds-v1.md)
//! D11): the primitives a kind test is written with
//! ([ADR-platform-layer-v1](../../../docs/specification/adr/adr-platform-layer-v1.md)).
//!
//! A `match` on a kind whose arms only narrow is emitted once, generic, as an
//! `if` chain over these tests; which arm runs is decided there, in the
//! emitted Nikaia. Each function here answers one question about one kind's
//! representation - *is this type that one*, *this value as it* - and decides
//! nothing else. Each is a comparison of type ids, a constant once inlined,
//! so an optimised build keeps the one arm the type takes. Lifetimes do not
//! enter the test, so a borrowed `&str` is text as a `String` is
//! (`text_key::of`); `std::any::Any` would refuse it.

use std::rc::Rc;
use std::sync::Arc;

use crate::block::Text;
use crate::bytes::Bytes;
use crate::tether::{Held, Keep, Turn};

/// Whether `K` is the scalar `S` (`i64`, `i32`, `u8`, `u64`, `u32`, `f64`,
/// `bool`, `char`).
#[inline(always)]
pub fn is<S: Copy + 'static, K: ?Sized>() -> bool {
    text_key::same::<K, S>()
}

/// The value of `value` as the scalar `S`, where `K` is `S`.
#[inline(always)]
pub fn scalar<S: Copy + 'static, K: ?Sized>(value: &K) -> Option<S> {
    text_key::cast_ref::<S, K>(value).copied()
}

/// A scalar `S` an arm made, as the `K` it is, where `K` is `S`.
#[inline(always)]
pub fn hand<S: Copy + 'static, K>(value: S) -> Option<K> {
    text_key::hand::<S, K>(value)
}

/// Whether `K` is text: `str`, `&str`, `String`, `block::Text` or a
/// `tether::Held`.
#[inline(always)]
pub fn is_text<K: ?Sized>() -> bool {
    text_key::is_text::<K>()
        || text_key::same::<K, Text>()
        || text_key::same::<K, Held<Arc<Keep>>>()
        || text_key::same::<K, Held<Rc<Keep>>>()
        || text_key::same::<K, Held<Turn>>()
}

/// The text of `value`, where `K` is text.
#[inline(always)]
pub fn text<K: ?Sized>(value: &K) -> Option<&str> {
    text_key::text(value)
        .or_else(|| text_key::cast_ref::<Text, K>(value).map(Text::as_str))
        .or_else(|| crate::tether::held_text(value))
}

/// Whether `K` is bytes: `[u8]`, `&[u8]` or `Bytes`.
#[inline(always)]
pub fn is_bytes<K: ?Sized>() -> bool {
    text_key::same::<K, [u8]>() || text_key::same::<K, &[u8]>() || text_key::same::<K, Bytes>()
}

/// The bytes of `value`, where `K` is bytes.
#[inline(always)]
pub fn bytes<K: ?Sized>(value: &K) -> Option<&[u8]> {
    if text_key::same::<K, [u8]>() || text_key::same::<K, &[u8]>() {
        return text_key::slice_bytes(value);
    }
    text_key::cast_ref::<Bytes, K>(value).map(Bytes::as_slice)
}
