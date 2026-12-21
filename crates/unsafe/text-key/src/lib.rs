//! **Whether a key type is text or a run of bytes, decided per type when
//! compiling**, and the key's bytes where it is ([ADR-grammar-lowering-v1](../../../../docs/specification/adr/adr-grammar-lowering-v1.md)
//! D5).
//!
//! The caller is `nikaia-std`'s map (`map.rs`): one type for every key, which
//! hashes and compares a text key a word at a time instead of through `str`'s
//! `==` (a call of `memcmp`). Rust has no specialisation, so the map asks
//! [`bytes`] for the key's bytes: `Some` for the text types below, `None` for
//! every other type. The answer is a comparison of two type ids, both
//! constants once the call is inlined, so the optimiser keeps one branch and
//! nothing is decided at run time.
//!
//! The type id of a type that may hold a lifetime (`&'a str`) is taken as
//! `dtolnay`'s `typeid` crate takes it: through a trait object whose lifetime
//! is widened to `'static`, which only names the type and touches no value.
//! Lifetimes do not enter a type id, so `&'a str` and `&'static str` are one
//! type here, which is the point. Every `unsafe`, and the argument for it, is
//! listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

extern crate alloc;

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::TypeId;
use core::marker::PhantomData;

/// The type id of `T`, lifetimes erased.
#[inline(always)]
pub fn of<T: ?Sized>() -> TypeId {
    trait NonStaticAny {
        fn get_type_id(&self) -> TypeId
        where
            Self: 'static;
    }
    impl<T: ?Sized> NonStaticAny for PhantomData<T> {
        #[inline(always)]
        fn get_type_id(&self) -> TypeId
        where
            Self: 'static,
        {
            TypeId::of::<T>()
        }
    }
    let phantom = PhantomData::<T>;
    let erased: &dyn NonStaticAny = &phantom;
    // SAFETY: only the lifetime bound of the trait object changes; the call
    // reads no value (a `PhantomData` has none) and returns a type id, which
    // holds no reference.
    let widened =
        unsafe { core::mem::transmute::<&dyn NonStaticAny, &'static dyn NonStaticAny>(erased) };
    widened.get_type_id()
}

/// Whether `A` and `B` are one type, lifetimes aside.
#[cfg(not(kani))]
#[inline(always)]
pub fn same<A: ?Sized, B: ?Sized>() -> bool {
    of::<A>() == of::<B>()
}

/// Whether `A` and `B` are one type, lifetimes aside: under Kani, the two
/// ids compared as the pointers they are made of. `TypeId`'s `==` reads them
/// as one `u128`, an address cast CBMC cannot fold, so every branch on a
/// key's type stayed open and a map of `i64` keys unwound the long-text
/// compare (#2732). Equal pointers are equal bits, so the answer is the same.
#[cfg(kani)]
#[inline(always)]
pub fn same<A: ?Sized, B: ?Sized>() -> bool {
    // Kani proves 64-bit targets, where the id is two pointers; `transmute`
    // refuses any other size when compiling.
    type Parts = [*const (); 2];
    // SAFETY: a `TypeId` is 16 bytes of initialised data, an array of
    // pointers (`core::any::TypeId`'s field), and no pointer read is followed.
    let (a, b) = unsafe {
        (
            core::mem::transmute::<TypeId, Parts>(of::<A>()),
            core::mem::transmute::<TypeId, Parts>(of::<B>()),
        )
    };
    // Lane by lane, not the slice `==`, whose loop Kani would unwind.
    a[0] == b[0] && a[1] == b[1]
}

/// Whether `T` is one of the text types [`bytes`] reads.
#[inline(always)]
pub fn is_text<T: ?Sized>() -> bool {
    same::<T, str>()
        || same::<T, &str>()
        || same::<T, String>()
        || same::<T, &String>()
        || same::<T, Box<str>>()
        || same::<T, Rc<str>>()
        || same::<T, Arc<str>>()
        || same::<T, Cow<'_, str>>()
}

/// The bytes of `x` where `T` is text: `str`, `&str`, `String`, `&String`,
/// `Box<str>`, `Rc<str>`, `Arc<str>` or `Cow<str>`. `None` for every other
/// type. They are the bytes `str`'s `Hash` and `==` read, so a hash or a
/// comparison of them is that of the text.
#[inline(always)]
pub fn bytes<T: ?Sized>(x: &T) -> Option<&[u8]> {
    if same::<T, str>() {
        // SAFETY: `T` is `str`, so `&T` is `&str`: the same reference, the
        // same length in its metadata. Never reached for a sized `T`.
        let s = unsafe { core::mem::transmute_copy::<&T, &str>(&x) };
        return Some(s.as_bytes());
    }
    // The rest are sized, so a thin cast keeps the address and the type is
    // the one the id says; only a lifetime inside it may differ, and the
    // bytes handed back live as long as the borrow of `x`.
    let p = x as *const T;
    if same::<T, &str>() {
        // SAFETY: `T` is `&str` up to its lifetime; the `str` it points to
        // outlives the borrow of `x` that the result is tied to.
        return Some(unsafe { *(p as *const &str) }.as_bytes());
    }
    if same::<T, String>() {
        // SAFETY: `T` is `String`.
        return Some(unsafe { &*(p as *const String) }.as_bytes());
    }
    if same::<T, &String>() {
        // SAFETY: `T` is `&String` up to its lifetime, as for `&str`.
        return Some(unsafe { *(p as *const &String) }.as_bytes());
    }
    if same::<T, Box<str>>() {
        // SAFETY: `T` is `Box<str>`.
        return Some(unsafe { &*(p as *const Box<str>) }.as_bytes());
    }
    if same::<T, Rc<str>>() {
        // SAFETY: `T` is `Rc<str>`.
        return Some(unsafe { &*(p as *const Rc<str>) }.as_bytes());
    }
    if same::<T, Arc<str>>() {
        // SAFETY: `T` is `Arc<str>`.
        return Some(unsafe { &*(p as *const Arc<str>) }.as_bytes());
    }
    if same::<T, Cow<'_, str>>() {
        // SAFETY: `T` is `Cow<str>` up to its lifetime, as for `&str`.
        return Some(unsafe { &*(p as *const Cow<'_, str>) }.as_bytes());
    }
    None
}

/// The text of `x` where `T` is text, as [`bytes`] reads it: `str`, `&str`,
/// `String`, `&String`, `Box<str>`, `Rc<str>`, `Arc<str>` or `Cow<str>`.
/// `None` for every other type.
#[inline(always)]
pub fn text<T: ?Sized>(x: &T) -> Option<&str> {
    let read = bytes(x)?;
    // SAFETY: `bytes` answers only for the text types above, and hands back
    // the bytes of their `str`, which are UTF-8.
    Some(unsafe { core::str::from_utf8_unchecked(read) })
}

/// `x` as a `&U` where `T` is `U` (ADR-type-kinds-v1 D11): how a generic
/// function hands a value of its type parameter to the arm of a kind test
/// as the type the arm names. `U` holds no lifetime, so one id is one type.
/// `None` for every other type.
#[inline(always)]
pub fn cast_ref<U: 'static, T: ?Sized>(x: &T) -> Option<&U> {
    if same::<T, U>() {
        // SAFETY: `T`'s id is `U`'s, and `U` has no lifetime the id could
        // have left out, so `T` is `U`: sized, and a thin cast keeps the
        // address. The borrow handed back is the borrow of `x`.
        return Some(unsafe { &*(x as *const T as *const U) });
    }
    None
}

/// `x` as a `T` where `T` is `U` (ADR-type-kinds-v1 D10): how the arm of a
/// kind test hands a value it made of the arm's type back as the type
/// parameter's. `U` is `Copy` and holds no lifetime. `None` for every other
/// type.
#[inline(always)]
pub fn hand<U: Copy + 'static, T>(x: U) -> Option<T> {
    if same::<T, U>() {
        // SAFETY: `T`'s id is `U`'s and `U` has no lifetime, so `T` is `U`:
        // the same size and layout. `U` is `Copy`, so nothing is dropped twice.
        return Some(unsafe { core::mem::transmute_copy::<U, T>(&x) });
    }
    None
}

/// Whether `T` is one of the byte-run types [`slice_bytes`] reads.
#[inline(always)]
pub fn is_slice<T: ?Sized>() -> bool {
    same::<T, [u8]>()
        || same::<T, &[u8]>()
        || same::<T, Vec<u8>>()
        || same::<T, &Vec<u8>>()
        || same::<T, Box<[u8]>>()
}

/// The bytes of `x` where `T` is a run of bytes: `[u8]`, `&[u8]`, `Vec<u8>`,
/// `&Vec<u8>` or `Box<[u8]>`. `None` for every other type, text included.
/// They are the bytes `[u8]`'s `Hash` and `==` read; its `Hash` writes the
/// length first, which a caller hashing them itself must do too.
#[inline(always)]
pub fn slice_bytes<T: ?Sized>(x: &T) -> Option<&[u8]> {
    if same::<T, [u8]>() {
        // SAFETY: `T` is `[u8]`, so `&T` is `&[u8]`: the same reference, the
        // same length in its metadata. Never reached for a sized `T`.
        return Some(unsafe { core::mem::transmute_copy::<&T, &[u8]>(&x) });
    }
    // The rest are sized: a thin cast keeps the address, as in `bytes`.
    let p = x as *const T;
    if same::<T, &[u8]>() {
        // SAFETY: `T` is `&[u8]` up to its lifetime; the bytes it points to
        // outlive the borrow of `x` that the result is tied to.
        return Some(unsafe { *(p as *const &[u8]) });
    }
    if same::<T, Vec<u8>>() {
        // SAFETY: `T` is `Vec<u8>`.
        return Some(unsafe { &*(p as *const Vec<u8>) }.as_slice());
    }
    if same::<T, &Vec<u8>>() {
        // SAFETY: `T` is `&Vec<u8>` up to its lifetime, as for `&[u8]`.
        return Some(unsafe { *(p as *const &Vec<u8>) }.as_slice());
    }
    if same::<T, Box<[u8]>>() {
        // SAFETY: `T` is `Box<[u8]>`.
        return Some(unsafe { &**(p as *const Box<[u8]>) });
    }
    None
}

/// Kani's bounded proofs of every key type (`cargo kani`, #2554).
#[cfg(kani)]
mod proofs;

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn every_text_type_gives_its_bytes() {
        let owned = "Hamburg".to_string();
        let view: &str = &owned;
        assert_eq!(bytes(view), Some(&b"Hamburg"[..]));
        assert_eq!(bytes(&view), Some(&b"Hamburg"[..]));
        assert_eq!(bytes(&owned), Some(&b"Hamburg"[..]));
        assert_eq!(bytes(&&owned), Some(&b"Hamburg"[..]));
        let boxed: Box<str> = view.into();
        assert_eq!(bytes(&boxed), Some(&b"Hamburg"[..]));
        let rc: Rc<str> = view.into();
        assert_eq!(bytes(&rc), Some(&b"Hamburg"[..]));
        let arc: Arc<str> = view.into();
        assert_eq!(bytes(&arc), Some(&b"Hamburg"[..]));
        let cow: Cow<'_, str> = Cow::Borrowed(view);
        assert_eq!(bytes(&cow), Some(&b"Hamburg"[..]));
        assert_eq!(bytes(""), Some(&b""[..]));
    }

    #[test]
    fn other_types_are_not_text() {
        assert_eq!(bytes(&7_i64), None);
        assert_eq!(bytes(&[1_u8, 2][..]), None);
        assert_eq!(bytes(&(1, "a")), None);
        assert_eq!(bytes(&Some("a")), None);
        assert_eq!(bytes(&'a'), None);
        assert!(!is_text::<&&str>());
        assert!(is_text::<&'static str>());
    }

    #[test]
    fn every_byte_run_type_gives_its_bytes() {
        let owned: Vec<u8> = b"Hamburg".to_vec();
        let view: &[u8] = &owned;
        assert_eq!(slice_bytes(view), Some(&b"Hamburg"[..]));
        assert_eq!(slice_bytes(&view), Some(&b"Hamburg"[..]));
        assert_eq!(slice_bytes(&owned), Some(&b"Hamburg"[..]));
        assert_eq!(slice_bytes(&&owned), Some(&b"Hamburg"[..]));
        let boxed: Box<[u8]> = view.into();
        assert_eq!(slice_bytes(&boxed), Some(&b"Hamburg"[..]));
        assert_eq!(slice_bytes(&b""[..]), Some(&b""[..]));
        assert_eq!(slice_bytes("Hamburg"), None);
        assert_eq!(slice_bytes(&7_i64), None);
        assert!(is_slice::<&'static [u8]>());
        assert!(!is_slice::<&&[u8]>());
        assert!(!is_text::<[u8]>());
    }

    #[test]
    fn lifetimes_do_not_count() {
        fn local<'a>(_: &'a str) -> bool {
            same::<&'a str, &'static str>()
        }
        let owned = "x".to_string();
        assert!(local(owned.as_str()));
        assert!(!same::<u32, i32>());
    }
}
