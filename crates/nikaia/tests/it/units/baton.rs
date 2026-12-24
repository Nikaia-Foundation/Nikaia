//! What `src/baton.rs` does, asked from outside it.

use nikaia::baton::out_of;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

#[test]
fn a_full_slot_gives_its_value() {
    assert_eq!(out_of(Some(3), "the walk"), 3);
}

#[test]
#[should_panic(expected = "the walk is already out on a crossing: ")]
fn a_nested_crossing_names_itself() {
    let mut slot = Some(1);
    let _outer = slot.take();
    out_of(slot, "the walk");
}
