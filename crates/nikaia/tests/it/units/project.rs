//! What `src/project.rs` does, asked from outside it.

use nikaia::manifest::Manifest;
use nikaia::project::*;
use nikaia_compiler::project_tests;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

#[test]
fn cpu_comes_after_the_users_rustflags() {
    let e = |encoded: Option<&str>, plain: Option<&str>, cpu: &str| {
        nikaia_compiler::project_settings::encoded_with_cpu(encoded, plain, cpu)
    };
    assert_eq!(e(None, None, "x86-64-v3"), None);
    assert_eq!(
        e(None, Some(" -C  overflow-checks=off "), "x86-64-v3").unwrap(),
        "-C\x1foverflow-checks=off\x1f-C\x1ftarget-cpu=x86-64-v3"
    );
    assert_eq!(
        e(Some("-C\x1ftarget-cpu=x86-64"), Some("-g"), "x86-64-v3").unwrap(),
        "-C\x1ftarget-cpu=x86-64\x1f-C\x1ftarget-cpu=x86-64-v3"
    );
    assert_eq!(
        e(Some(""), None, "znver4").unwrap(),
        "-C\x1ftarget-cpu=znver4"
    );
}

/// #823: only the Nikaia compiler's `error[NKxxxx]` is a refusal.
#[test]
fn a_rustc_failure_is_no_refusal() {
    assert!(project_tests::is_refusal("error[NK1103]: mismatched\n"));
    assert!(project_tests::is_refusal("error: expected `)`\n"));
    assert!(!project_tests::is_refusal(
        "error[E0308]: mismatched\nerror: could not compile `p`\n"
    ));
    assert!(!project_tests::is_refusal(
        "error[NK1103]: x\nerror: could not compile `p`\n"
    ));
    assert!(!project_tests::is_refusal("warning: unused\n"));
}

/// `--locked` names the entry a changed line belongs to.
///
/// A contract line is short and repeats; since ADR-288 `sync` is the
/// commonest line in the file. Reporting three bare `sync = true` lines
/// tells a reader that something moved and leaves them to find out what,
/// which is not the narrated diff 13.5 asks for.
#[test]
fn a_locked_diff_says_whose_contract_moved() {
    let committed = "version = 1\n\n[fn.\"a\"]\nsync = true\n\n[fn.\"b\"]\n";
    let built = "version = 1\n\n[fn.\"a\"]\nsync = true\n\n[fn.\"b\"]\nsync = \"inferred\"\n";

    assert_eq!(
        changed_lines(built, committed),
        ["  [fn.\"b\"]", "      sync = \"inferred\""]
    );
}

/// An entry is named once, however many of its lines changed.
#[test]
fn an_entry_is_named_once_for_all_of_its_changes() {
    let committed = "version = 1\n\n[fn.\"a\"]\n";
    let built = "version = 1\n\n[fn.\"a\"]\nsync = \"inferred\"\nthrows = true\n";

    assert_eq!(
        changed_lines(built, committed),
        [
            "  [fn.\"a\"]",
            "      sync = \"inferred\"",
            "      throws = true"
        ]
    );
}

/// A wholly new entry names itself, and is not named twice.
#[test]
fn a_new_entry_names_itself_once() {
    let committed = "version = 1\n";
    let built = "version = 1\n\n[fn.\"z\"]\nsync = \"inferred\"\nthrows = true\n";

    assert_eq!(
        changed_lines(built, committed),
        [
            "  [fn.\"z\"]",
            "      sync = \"inferred\"",
            "      throws = true"
        ]
    );
}

/// A header line belongs to no entry and is reported on its own - which is
/// what a toolchain upgrade changing the inference looks like.
#[test]
fn a_changed_header_is_reported_without_an_entry() {
    let committed = "version = 1\ninference = \"stage0-signatures\"\n";
    let built = "version = 1\ninference = \"stage0-signatures+sync-bodies\"\n";

    assert_eq!(
        changed_lines(built, committed),
        ["  inference = \"stage0-signatures+sync-bodies\""]
    );
}

/// The runtime the emitted Rust names: `std` by path into the sysroot, the
/// other two from the declarations `build.rs` baked in. Written down a second
/// time, the copies would drift and a program would link two `winnow`s.
#[test]
fn the_runtime_travels_with_the_compiler() {
    let runtime = runtime_dependencies(
        "use ::winnow_grammar::rt; use nikaia_std::prelude;",
        &nikaia::emit::Build::default(),
    )
    .expect("the declarations this compiler was built with parse");
    assert!(runtime["nikaia-std"].get("path").is_some());
    assert!(runtime.contains_key("winnow-grammar"));
    assert!(
        runtime.contains_key("winnow"),
        "a grammar expansion writes `winnow::Parser` too"
    );
}

/// A grammar's expansion tests `feature = "trace"` in the crate that
/// holds it, so that crate declares it (0.0.230, issue #163 before it), forwarding
/// to `winnow-grammar`'s. A program without a grammar declares no feature.
#[test]
fn a_program_with_a_grammar_declares_trace() {
    let with = runtime_dependencies("use ::winnow_grammar::rt;", &nikaia::emit::Build::default())
        .expect("resolves");
    assert_eq!(
        runtime_features(&with)["trace"],
        ["winnow-grammar/trace".to_text()]
    );
    let without = runtime_dependencies("use nikaia_std::prelude;", &nikaia::emit::Build::default())
        .expect("resolves");
    assert!(runtime_features(&without).is_empty());
}

/// A program that names none of them declares none of them, and fetches
/// nothing at all.
#[test]
fn a_program_that_names_no_runtime_depends_on_nothing() {
    let runtime = runtime_dependencies(
        "fn main() { println!(\"hi\"); }",
        &nikaia::emit::Build::default(),
    )
    .expect("resolves");
    assert!(runtime.is_empty(), "{runtime:?}");
}

/// ADR-037 D1: the machine decides what a panic does, and that reaches the
/// Cargo profile (ADR-002 D1).
#[test]
fn the_machine_decides_the_panic_strategy() {
    let native = Settings::resolve(&Manifest::default(), None).expect("resolves");
    assert_eq!(native.panic_strategy(), "unwind");

    // Resolving for another target would set it for the whole process, and
    // the tests beside this one would check their programs for it.
    let mut wasm = native;
    wasm.build.target = nikaia::testing::emit::Target::Wasm32Unknown;
    assert_eq!(
        wasm.panic_strategy(),
        "abort",
        "WebAssembly traps and has no stack to unwind"
    );
}
