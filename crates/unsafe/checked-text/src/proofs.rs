//! **Kani's bounded proofs of the check** (#2554): for every byte string up
//! to a bound, `CheckedText` and `OnDemand` accept exactly when
//! `std::str::from_utf8` does, at the same first bad byte, and the text read
//! back is the input's own bytes; `CheckedRun` hands out text only of a
//! stretch `from_utf8` accepts. The bounds of each harness are in `README.md`, *Kani's
//! proofs*.

use super::*;

/// The longest byte string the harnesses build.
const LONGEST: usize = 8;

/// The longest byte string `CheckedRun`'s harness builds: two ranges over
/// eight bytes ran CBMC out of memory.
const SHORTER: usize = 4;

/// Any `N` or fewer bytes.
fn any_bytes<const N: usize>(bytes: &[u8; N]) -> &[u8] {
    let len: usize = kani::any();
    kani::assume(len <= N);
    &bytes[..len]
}

/// `from_utf8`'s answer: `Ok`, or the first byte that is not text.
fn reference(bytes: &[u8]) -> Result<(), usize> {
    std::str::from_utf8(bytes)
        .map(|_| ())
        .map_err(|e| e.valid_up_to())
}

#[kani::proof]
#[kani::unwind(10)]
fn check_accepts_what_from_utf8_accepts() {
    let all: [u8; LONGEST] = kani::any();
    let bytes = any_bytes(&all);
    match CheckedText::check(bytes) {
        Ok(text) => {
            assert_eq!(reference(bytes), Ok(()));
            assert!(std::ptr::eq(text.as_str().as_bytes(), bytes));
            assert!(std::ptr::eq(text.into_str().as_bytes(), bytes));
        }
        Err(at) => assert_eq!(reference(bytes), Err(at)),
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn an_owned_text_reads_back_as_its_bytes() {
    let all: [u8; LONGEST] = kani::any();
    let len = any_bytes(&all).len();
    let mut owned = all.to_vec();
    owned.truncate(len);
    // The buffer itself comes back, so its bytes are the input's own.
    let (at, len) = (owned.as_ptr(), owned.len());
    match CheckedText::check(owned) {
        Ok(text) => {
            assert_eq!(reference(&all[..len]), Ok(()));
            assert!(text.as_str().as_ptr() == at && text.as_str().len() == len);
            let string = text.into_string();
            assert!(string.as_ptr() == at && string.len() == len);
        }
        Err(bad) => assert_eq!(reference(&all[..len]), Err(bad)),
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn on_demand_accepts_what_from_utf8_accepts() {
    let all: [u8; LONGEST] = kani::any();
    let bytes = any_bytes(&all);
    let lazy = OnDemand::new(bytes);
    assert!(!lazy.is_checked());
    let first = lazy.text();
    assert!(lazy.is_checked());
    match first {
        Ok(text) => {
            assert_eq!(reference(bytes), Ok(()));
            assert!(std::ptr::eq(text.as_bytes(), bytes));
        }
        Err(at) => assert_eq!(reference(bytes), Err(at)),
    }
    assert_eq!(lazy.text().map(str::as_ptr), first.map(str::as_ptr));
}

#[kani::proof]
#[kani::unwind(10)]
fn a_checked_run_hands_out_only_text() {
    let all: [u8; SHORTER] = kani::any();
    let bytes = any_bytes(&all);
    let mut run = CheckedRun::new(bytes);
    assert!(run.text(0..0).is_none());
    let (start, end): (usize, usize) = (kani::any(), kani::any());
    kani::assume(start <= SHORTER + 1 && end <= SHORTER + 1);
    let to = run.check(start..end);
    let checked = run.checked().unwrap();
    assert_eq!(checked.end, to);
    // The stretch is text, and the whole of it is handed out.
    assert!(reference(&bytes[checked.clone()]).is_ok());
    assert!(std::ptr::eq(
        run.text(checked.clone()).unwrap().as_bytes(),
        &bytes[checked.clone()]
    ));
    // Any other range comes back only as text, and as its own bytes.
    let (from, until): (usize, usize) = (kani::any(), kani::any());
    kani::assume(from <= SHORTER + 1 && until <= SHORTER + 1);
    if let Some(text) = run.text(from..until) {
        assert!(checked.start <= from && from <= until && until <= checked.end);
        assert_eq!(reference(&bytes[from..until]), Ok(()));
        assert!(std::ptr::eq(text.as_bytes(), &bytes[from..until]));
    }
    // Reached mutably, it forgets the stretch.
    run.get_mut();
    assert!(run.checked().is_none() && run.text(checked).is_none());
}
