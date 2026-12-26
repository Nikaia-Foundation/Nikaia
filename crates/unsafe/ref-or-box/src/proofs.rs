//! **Kani's bounded proofs of the word's two sides** (#2554): a reference or
//! a box put in comes back as the same side at the same address, and
//! `Option` of it is one word. The bounds of each harness are in
//! `README.md`, *Kani's proofs*.

use super::*;

/// References to hand in: any of these four, each two-aligned.
static SITES: [u16; 4] = [3, 5, 7, 11];

#[kani::proof]
fn a_reference_comes_back_as_itself() {
    let i: usize = kani::any();
    kani::assume(i < SITES.len());
    let at: &'static u16 = &SITES[i];
    let mut word: RefOrBox<u16, u32> = RefOrBox::from_ref(at);
    match word.get() {
        Either::Ref(back) => assert!(std::ptr::eq(back, at)),
        Either::Boxed(_) => panic!("a reference came back as a box"),
    }
    assert!(word.boxed_mut().is_none());
}

#[kani::proof]
fn a_box_comes_back_as_itself() {
    let value: u32 = kani::any();
    let boxed = Box::new(value);
    let at: *const u32 = &*boxed;
    let mut word: RefOrBox<u16, u32> = RefOrBox::from_box(boxed);
    match word.get() {
        Either::Boxed(back) => {
            assert!(std::ptr::eq(back, at));
            assert_eq!(*back, value);
        }
        Either::Ref(_) => panic!("a box came back as a reference"),
    }
    let back = word.boxed_mut().expect("a box");
    assert!(std::ptr::eq(back, at));
    *back = value.wrapping_add(1);
    match word.get() {
        Either::Boxed(back) => assert_eq!(*back, value.wrapping_add(1)),
        Either::Ref(_) => panic!("a box came back as a reference"),
    }
    // Dropped here: Kani checks the box is freed once, through `Drop`.
}

#[kani::proof]
fn the_word_and_its_option_are_one_word() {
    assert_eq!(
        std::mem::size_of::<RefOrBox<u16, u32>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Option<RefOrBox<u16, u32>>>(),
        std::mem::size_of::<usize>()
    );
    let none: Option<RefOrBox<u16, u32>> = None;
    assert!(none.is_none());
}
