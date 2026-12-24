//! What `src/cexport.rs` does, asked from outside it.

use nikaia_compiler::cexport_model::cx_std_codes;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

/// **An `errno` is the target's** (ADR-284 D33): Linux's on both Linux
/// targets, WASI's under WebAssembly; the rest of `std`'s numbers are fixed.
#[test]
fn std_codes_are_the_targets_errno_or_fixed() {
    let numbers = |target: &str| -> Vec<i64> {
        cx_std_codes("io::IoError", target)
            .iter()
            .map(|code| code.number)
            .collect()
    };
    assert_eq!(numbers("x86_64-linux"), [2, 13, 84, 1000, 1001]);
    assert_eq!(numbers("aarch64-linux"), [2, 13, 84, 1000, 1001]);
    assert_eq!(numbers("wasm32-unknown"), [44, 2, 25, 1000, 1001]);
    assert_eq!(
        cx_std_codes("task::Crashed", "x86_64-linux")[0].number,
        1100
    );
    assert!(cx_std_codes("ConfigError", "x86_64-linux").is_empty());
}
