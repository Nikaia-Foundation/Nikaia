//! `a..=b` includes its end and `a..<b` stops before it
//! ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D28).
//!
//! **A spelling means the same in every place it stands**, so a reader has no
//! rule to hold in their head that the compiler can't help with.

use nikaia::testing::emit::{Build, emit_program};
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn emit(source: &str) -> String {
    let parsed = parse_to_ast(source).expect("the source parses");
    emit_program(&parsed, Build::default())
        .expect("it lowers")
        .rust
}

/// **`..<` stops before its end and `..=` includes it** (D28), and the two
/// lower to Rust's two.
#[test]
fn the_two_spellings_are_the_two_ranges() {
    assert!(emit("fn main() { for i in 0..<5 { } }").contains("for i in 0..5 {"));
    assert!(emit("fn main() { for i in 0..=5 { } }").contains("for i in 0..=5 {"));
}

/// **Both chains take both**, which is what says the head of a `for` and an
/// ordinary expression read the same two operators: the grammar keeps a second
/// expression chain for the positions where a `{` is a body rather than a
/// struct literal, and a spelling added to one and not the other is a form
/// that works in half the language.
#[test]
fn the_head_chain_reads_the_same_two() {
    // A range kept in a name is a value of its own (ADR-collections-v4 D29), `span` for
    // `..<` and `through` for `..=`; one written into the `for` is Rust's.
    assert!(emit("fn main() { let r = 0..<5\n for i in r { } }").contains("range::span(0i64, 5)"));
    assert!(emit("fn main() { if 3 > 2 { for i in 0..<5 { } } }").contains("0..5"));
    assert!(
        emit("fn main() { let r = 0..=5\n for i in r { } }").contains("range::through(0i64, 5)")
    );
}

/// **A slice reads them too**: `..=` is inclusive in a `for`, in a slice and in a
/// pattern alike.
#[test]
fn a_slice_reads_the_same_two() {
    let rust = emit("fn f(dna: ref String, k: i64) { let part = ref dna[0..<k] }");
    assert!(rust.contains("(0..k)"), "{rust}");
    let inclusive = emit("fn f(dna: ref String, k: i64) { let part = ref dna[0..=k] }");
    assert!(inclusive.contains("(0..=k)"), "{inclusive}");
}

/// **It still binds looser than every operator in it**, which is the reading a
/// loop head wants: `0..<n - 1` ends below `n - 1` rather than being a range
/// with something subtracted from it.
#[test]
fn it_binds_looser_than_its_arithmetic() {
    let rust = emit("fn f(n: i32) { for i in 1..<n - 1 { } }");
    assert!(rust.contains("for i in 1..n - 1 {"), "{rust}");
}
