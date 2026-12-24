//! What `src/emit/mod.rs` does, asked from outside it.

use nikaia::emit::Target;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

/// Every triple Rust knows is a target (ADR-037 D9); a short name and its
/// triple are one target; a bare-metal one is refused with what is missing.
#[test]
fn every_rust_triple_is_a_target() {
    let android = Target::parse("aarch64-android").expect("android");
    assert_eq!(
        android,
        Target::parse("aarch64-linux-android").expect("triple")
    );
    assert_eq!(android.triple(), "aarch64-linux-android");
    assert!(android.has_threads() && android.unbuildable(false).is_none());
    assert_eq!(
        Target::parse("x86_64-unknown-linux-gnu").expect("host triple"),
        Target::X86_64Linux
    );
    let board = Target::parse("thumbv7em-none-eabihf").expect("bare metal");
    assert!(board.is_bare_metal() && !board.has_threads());
    assert!(board.unbuildable(false).is_some());
    assert!(Target::parse("z80-spectrum").is_err());
}
