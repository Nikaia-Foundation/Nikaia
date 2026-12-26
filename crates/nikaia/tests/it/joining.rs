//! A block that joins on the executor pauses, and its branches travel in the
//! function's own channel
//! ([ADR-292](../../../docs/specification/adr/adr-292.md)).
//!
//! `overlap { … }` and `select { … }` are the two constructs that hand several
//! branches to the executor and wait there. Both were built before
//! [ADR-055](../../../docs/specification/adr/adr-055.md) made the lowering
//! `async` and before [ADR-280](../../../docs/specification/adr/adr-280.md)
//! gave the failure channel a type, and neither was asked again afterwards. So
//! each of them had a correct program that `rustc` refused, in a file the
//! author never wrote — [Part III C.1](../../../docs/specification/30-nikaia-tooling.md):
//!
//! * a block whose branches cannot pause left the enclosing function `sync`,
//!   and the vehicle's `.await` landed in a `fn` that is not `async` (`E0728`);
//! * a fallible branch was wrapped in `Ok::<_, Box<dyn Error>>` whatever the
//!   function's channel was, so the `?` under it could not convert (`E0277`).
//!
//! **These are run rather than read.** Both defects are about what the language
//! below accepts, and comparing the emitted string would say no more than that
//! this compiler agrees with itself. The programs run as tests of the language,
//! in `tests/language/src/joining.nika`; here stay the `sync` column, the
//! lowering, a failure that leaves `main`, and what `rustc` says.

use crate::common;
use nikaia::testing::contracts::{Ledger, LedgerOps};
use nikaia::testing::emit::{Build, emit_program};
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn lowered(source: &str) -> String {
    let parsed = parse_to_ast(source).expect("the source parses");
    emit_program(&parsed, Build::default())
        .expect("the source lowers")
        .rust
}

/// What the ledger derives for one function's `sync` column.
fn is_sync(source: &str, of: &str) -> bool {
    let parsed = parse_to_ast(source).expect("the source parses");
    Ledger::infer(&parsed).functions[of].sync_claim.is_sync()
}

/// A `select` over two arms that cannot pause.
const SYNC_SELECT: &str = "fn a() -> i64 { return 1 }\n\
                           fn b() -> i64 { return 2 }\n\
                           \n\
                           fn main() throws {\n\
                           \x20   select {\n\
                           \x20       x = a() => { println(f\"{x}\") }\n\
                           \x20       y = b() => { println(f\"{y}\") }\n\
                           \x20   }\n\
                           }\n";

/// An error type of this program's own, so the channel is a `Thrown<E>`.
const OWN_ERROR: &str = "enum LoadError {\n\
                         \x20   Missing(String),\n\
                         \x20   Broken(String),\n\
                         }\n\
                         \n\
                         impl Error for LoadError {\n\
                         \x20   fn message(ref self) -> String {\n\
                         \x20       match self {\n\
                         \x20           LoadError::Missing(w) => { return f\"{w} is missing\" }\n\
                         \x20           LoadError::Broken(w) => { return f\"{w} is broken\" }\n\
                         \x20       }\n\
                         \x20   }\n\
                         }\n\
                         \n\
                         fn load(which: String) -> String throws {\n\
                         \x20   if which == \"a\" {\n\
                         \x20       throw LoadError::Missing(which)\n\
                         \x20   }\n\
                         \x20   if which == \"b\" {\n\
                         \x20       throw LoadError::Broken(which)\n\
                         \x20   }\n\
                         \x20   return which\n\
                         }\n";

/// **D1: a `select` of arms that cannot pause is still a pause**: `task::race<n>`
/// is awaited, so the `sync` column and the lowering have to say so.
#[test]
fn a_select_of_arms_that_cannot_pause_is_a_pause() {
    assert!(!is_sync(SYNC_SELECT, "main"), "a `select` parks too");
    let rust = lowered(SYNC_SELECT);
    assert!(rust.contains("async fn __nikaia_main"), "{rust}");
}

// ---------------------------------------------------------------------------
// [ADR-292](../../../docs/specification/adr/adr-292.md): the block's outcome is
// one, and a handler on the block binds what the branches threw.
// ---------------------------------------------------------------------------

/// **D3: and `rustc` says nothing about any of it.**
///
/// Two of the shapes above were `unused_braces` and one was *unreachable call*
/// — warnings about generated files, which is
/// [Part III C.1](../../../docs/specification/30-nikaia-tooling.md) one
/// severity down. The handler with **one statement** over a named channel is
/// what reached the first, and a `throws` function whose body is a bare `throw`
/// the second; neither needs an `overlap` in it.
#[test]
fn rustc_says_nothing_about_the_generated_file() {
    let programs = [
        // A one-statement handler over a named channel: the envelope used to be
        // opened as a block wrapped around the handler.
        format!(
            "{OWN_ERROR}\n\
             fn main() throws {{\n\
             \x20   let got = load(\"a\") catch {{\n\
             \x20       println(f\"caught: {{error}}\")\n\
             \x20       return\n\
             \x20   }}\n\
             \x20   println(f\"{{got}}\")\n\
             }}\n"
        ),
        // A `throws` function whose body is a bare `throw`: `Ok(` around it is
        // `Ok(return Err(…))`.
        "enum Boom { Now }\n\
         \n\
         impl Error for Boom {\n\
         \x20   fn message(ref self) -> String { return \"boom\" }\n\
         }\n\
         \n\
         fn always() -> String throws {\n\
         \x20   throw Boom::Now\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   let got = always() catch { return }\n\
         \x20   println(f\"{got}\")\n\
         }\n"
        .to_text(),
    ];
    for (at, source) in programs.iter().enumerate() {
        let rust = lowered(source);
        let dir = common::scratch_dir(&format!("joining-quiet-{at}"));
        let file = dir.join("main.rs");
        std::fs::write(&file, &rust).expect("write the Rust");
        let out = common::compile(&file, &["-o", dir.join("program").to_str().expect("path")]);
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{said}\n--- the Rust ---\n{rust}");
        assert!(
            said.trim().is_empty(),
            "rustc said something about the file it was handed:\n{said}\n--- the Rust ---\n{rust}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
