//! **Kani's bounded proofs of every key type** (#2554): for each text type
//! and each byte-run type the crate knows, the bytes read back are the key's
//! own (the same address and length), every other type reads as none, and
//! `cast_ref` and `hand` give back the value they were given. The bounds of
//! each harness are in `README.md`, *Kani's proofs*.

use super::*;

/// The longest key the harnesses build.
const LONGEST: usize = 4;

/// Any text of `LONGEST` or fewer bytes.
fn any_text(bytes: &[u8; LONGEST]) -> &str {
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    let text = core::str::from_utf8(&bytes[..len]);
    kani::assume(text.is_ok());
    text.unwrap()
}

/// Any run of `LONGEST` or fewer bytes.
fn any_run(bytes: &[u8; LONGEST]) -> &[u8] {
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    &bytes[..len]
}

/// `bytes` and `text` of `key` are `own`, the bytes of its `str`, and
/// `slice_bytes` has none.
fn reads_as_text<T: ?Sized>(key: &T, own: &str) {
    assert!(is_text::<T>() && !is_slice::<T>());
    assert!(core::ptr::eq(bytes(key).unwrap(), own.as_bytes()));
    assert!(core::ptr::eq(text(key).unwrap(), own));
    assert!(slice_bytes(key).is_none());
}

/// `slice_bytes` of `key` is `own`, and `bytes` has none.
fn reads_as_run<T: ?Sized>(key: &T, own: &[u8]) {
    assert!(is_slice::<T>() && !is_text::<T>());
    assert!(core::ptr::eq(slice_bytes(key).unwrap(), own));
    assert!(bytes(key).is_none());
}

#[kani::proof]
#[kani::unwind(6)]
fn borrowed_text_reads_as_its_own_bytes() {
    let bytes: [u8; LONGEST] = kani::any();
    let key = any_text(&bytes);
    reads_as_text::<str>(key, key);
    reads_as_text::<&str>(&key, key);
    let cow: Cow<'_, str> = Cow::Borrowed(key);
    reads_as_text(&cow, key);
}

#[kani::proof]
#[kani::unwind(6)]
fn owned_text_reads_as_its_own_bytes() {
    let bytes: [u8; LONGEST] = kani::any();
    let key = String::from(any_text(&bytes));
    reads_as_text::<String>(&key, key.as_str());
    reads_as_text::<&String>(&&key, key.as_str());
    let boxed: Box<str> = key.as_str().into();
    reads_as_text(&boxed, &boxed);
    let rc: Rc<str> = key.as_str().into();
    reads_as_text(&rc, &rc);
    let arc: Arc<str> = key.as_str().into();
    reads_as_text(&arc, &arc);
    let cow: Cow<'_, str> = Cow::Owned(key.clone());
    reads_as_text(&cow, &cow);
}

#[kani::proof]
#[kani::unwind(6)]
fn byte_runs_read_as_their_own_bytes() {
    let bytes: [u8; LONGEST] = kani::any();
    let key = any_run(&bytes);
    reads_as_run::<[u8]>(key, key);
    reads_as_run::<&[u8]>(&key, key);
    let owned: Vec<u8> = key.to_vec();
    reads_as_run::<Vec<u8>>(&owned, &owned);
    reads_as_run::<&Vec<u8>>(&&owned, &owned);
    let boxed: Box<[u8]> = key.into();
    reads_as_run(&boxed, &boxed);
}

#[kani::proof]
fn other_types_read_as_none() {
    let word: u32 = kani::any();
    assert!(!is_text::<u32>() && !is_slice::<u32>());
    assert!(bytes(&word).is_none() && slice_bytes(&word).is_none());
    let run: [u8; LONGEST] = kani::any();
    assert!(bytes(&run).is_none() && slice_bytes(&run).is_none());
    let chars: Vec<char> = Vec::new();
    assert!(bytes(&chars).is_none() && slice_bytes(&chars).is_none());
}

#[kani::proof]
fn cast_ref_and_hand_give_the_value_back() {
    let word: u64 = kani::any();
    assert!(core::ptr::eq(cast_ref::<u64, u64>(&word).unwrap(), &word));
    assert!(cast_ref::<u32, u64>(&word).is_none());
    assert_eq!(hand::<u64, u64>(word), Some(word));
    assert!(hand::<u64, i64>(word).is_none());
}
