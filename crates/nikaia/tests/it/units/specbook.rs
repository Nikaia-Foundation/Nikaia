//! What `src/specbook.rs` does, asked from outside it.

use nikaia_compiler::specbook::{discusses_a_refusal, is_a_sketch};
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

/// **A diagnostic's name is a mark** (#125): the text is lowered before
/// it is asked, and the Rust asked it for `error[NK` in capitals, so the
/// mark never matched and `// without throws: error[NK2701]` read as a
/// page discussing nothing.
#[test]
fn a_named_diagnostic_is_a_refusal_discussed() {
    assert!(discusses_a_refusal(
        "fn tally() -> i64 throws {   // without `throws`: error[NK2701]"
    ));
    assert!(!discusses_a_refusal("fn tally() -> i64 throws {"));
}

#[test]
fn a_spread_is_code_and_an_elision_is_a_sketch() {
    assert!(!is_a_sketch("pub fn execute(self; ...args: Self::dsl) {"));
    assert!(is_a_sketch(
        "fn process_image(path: String) -> Image { ... }"
    ));
    assert!(is_a_sketch("let kasse: SharedMut[i32] = ..."));
    assert!(is_a_sketch("Account(…)"));
}
