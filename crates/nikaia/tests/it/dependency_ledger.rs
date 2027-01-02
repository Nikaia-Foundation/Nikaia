//! A consumer reads a dependency's ledger, and derives it again only where its
//! sources changed ([ADR-100](../../../docs/specification/adr/adr-100.md) D1
//! and D3).
//!
//! **Why believing is the correct answer and not merely the quick one.** A
//! package's own build has that package's own dependencies in view and a
//! consumer's build deliberately does not
//! ([ADR-286](../../../docs/specification/adr/adr-286.md) D21), so an answer
//! derived on the consumer's side can only be the same or worse — and two
//! builds deriving one function differently is a program that awaits an `i64`.
//! The reverted settling pass in issue #228 is that failure, measured.
//!
//! **And why it is safe.** A ledger is never believed against its own sources:
//! the header names the units it was derived from and their SHA-256, and a hash
//! that does not match is a derivation rather than a belief. Everything here is
//! about that one decision — which is why half of these tests are about the
//! ledger *not* being believed.

use crate::common;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use nikaia::testing::contracts::{STD, Sync};
use nikaia::testing::modules::{Dependency, Program};

/// A program and one package it depends on by path, as directories.
fn a_program_and_a_package(purpose: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = common::scratch_dir(purpose);
    std::fs::create_dir_all(dir.join("app/src")).expect("the program");
    std::fs::create_dir_all(dir.join("lib/src")).expect("the package");
    for (file, contents) in files {
        std::fs::write(dir.join(file), contents).expect("a source");
    }
    dir
}

/// What `project::packages_of` hands `Program::read_with`, built here so the
/// test can put a ledger beside the package and say what happens.
fn depends_on(root: &Path) -> Vec<Dependency> {
    vec![Dependency {
        name: "lib".to_text(),
        written: "lib".to_text(),
        module: String::new(),
        root: root.to_path_buf(),
        src: root.join("src"),
        reachable: BTreeSet::new(),
        renames: BTreeMap::new(),
        lowered: None,
        beneath: false,
        inside: false,
        for_tests: false,
        cycle: Default::default(),
        directory_sources: Default::default(),
        directories: Default::default(),
        rows: Vec::new(),
        paths: Default::default(),
    }]
}

const LIB: &str = "pub fn hello() -> i64 {\n    return 1\n}\n";
const APP: &str = "use lib\n\nfn caller() -> i64 {\n    return lib::hello()\n}\n\nfn main() { }\n";

/// **The consumer resolves a call into its dependency**, which is the whole of
/// D1 from the consumer's side: `lib::hello` is an answer rather than an
/// absence - and the answer is what `lib`'s source **promised**
/// ([ADR-288](../../../docs/specification/adr/adr-288.md) D28), not what its
/// body happens to be today. `hello` writes no `sync`, so `caller` may pause;
/// written, `caller` earns its `sync`. Either way the entry stays `"inferred"`
/// in the program's contracts, because that is what the lowering reads (D3).
#[test]
fn a_call_into_a_dependency_is_answered_from_its_ledger() {
    let dir = a_program_and_a_package(
        "dependency-ledger-resolves",
        &[("lib/src/main.nika", LIB), ("app/src/main.nika", APP)],
    );
    let read = || {
        Program::read_with(
            &dir.join("app/src/main.nika"),
            &depends_on(&dir.join("lib")),
        )
        .expect("the program reads")
    };

    let program = read();
    assert_eq!(
        program.contracts.functions["caller"].sync_claim,
        Sync::No,
        "`hello` never promised `sync`, so a caller in another package counts it as one \
         that may pause"
    );
    assert_eq!(
        program.contracts.functions["lib::hello"].sync_claim,
        Sync::Inferred
    );

    std::fs::write(
        dir.join("lib/src/main.nika"),
        "pub fn hello() -> i64 sync {\n    return 1\n}\n",
    )
    .expect("promise it");
    assert_eq!(
        read().contracts.functions["caller"].sync_claim,
        Sync::Inferred,
        "a written `sync` is a promise the caller may count on"
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// **A ledger whose hashes match is believed**, down to a claim the sources do
/// not support.
///
/// The claim is the test. A ledger saying `hello` **pauses** is one no
/// inference over those sources would produce, so a consumer that comes out
/// with `Sync::No` read the file rather than the body — which is what being
/// believed means, and the only way to show it without counting work.
#[test]
fn a_ledger_whose_hashes_match_is_believed() {
    let dir = a_program_and_a_package(
        "dependency-ledger-believed",
        &[("lib/src/main.nika", LIB), ("app/src/main.nika", APP)],
    );

    let mut shipped = nikaia::ledger_columns::ledger_empty();
    shipped.sources = BTreeMap::from([(
        "main.nika".to_text(),
        String::from(orchestrator::cache::sha256_hex(LIB.as_bytes())),
    )]);
    shipped.functions.insert(
        "hello".to_text(),
        nikaia::testing::contracts::FnContract {
            public: true,
            sync_claim: Sync::No,
            ..nikaia::testing::contracts::FnContract::empty()
        },
    );
    std::fs::write(
        dir.join("lib/nikaia.contracts"),
        nikaia_compiler::ledger_text::ledger_text(&shipped),
    )
    .expect("ship it");
    // **The hashes are in the record beside it** (ADR-251 D1).
    std::fs::write(
        dir.join("lib/nikaia.derived"),
        nikaia_compiler::ledger_text::derived_text(&shipped),
    )
    .expect("and what it was derived from");

    let program = Program::read_with(
        &dir.join("app/src/main.nika"),
        &depends_on(&dir.join("lib")),
    )
    .expect("the program reads");
    assert_eq!(
        program.contracts.functions["lib::hello"].sync_claim,
        Sync::No,
        "the shipped answer is the one that counts, not this build's"
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// **And a ledger whose hashes do not is derived again.**
///
/// The same false claim, with one byte of the source changed after the ledger
/// was written. Believing here would be reading a promise about a file that is
/// no longer there, which is the polarity
/// [ADR-010](../../../docs/specification/adr/adr-010.md) D1 forbids: a stale
/// `touches` is a data race with no message.
#[test]
fn a_ledger_whose_sources_moved_is_derived_again() {
    let dir = a_program_and_a_package(
        "dependency-ledger-stale",
        &[("lib/src/main.nika", LIB), ("app/src/main.nika", APP)],
    );

    let mut shipped = nikaia::ledger_columns::ledger_empty();
    shipped.sources = BTreeMap::from([(
        "main.nika".to_text(),
        String::from(orchestrator::cache::sha256_hex(LIB.as_bytes())),
    )]);
    shipped.functions.insert(
        "hello".to_text(),
        nikaia::testing::contracts::FnContract {
            public: true,
            sync_claim: Sync::No,
            ..nikaia::testing::contracts::FnContract::empty()
        },
    );
    std::fs::write(
        dir.join("lib/nikaia.contracts"),
        nikaia_compiler::ledger_text::ledger_text(&shipped),
    )
    .expect("ship it");
    std::fs::write(
        dir.join("lib/nikaia.derived"),
        nikaia_compiler::ledger_text::derived_text(&shipped),
    )
    .expect("and what it was derived from");
    std::fs::write(
        dir.join("lib/src/main.nika"),
        "pub fn hello() -> i64 {\n    return 2\n}\n",
    )
    .expect("the source moves on without it");

    let program = Program::read_with(
        &dir.join("app/src/main.nika"),
        &depends_on(&dir.join("lib")),
    )
    .expect("the program reads");
    assert_eq!(
        program.contracts.functions["lib::hello"].sync_claim,
        Sync::Inferred,
        "a hash that does not match is a derivation, never a belief"
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// **A ledger with no `[sources]` at all is not believed either.**
///
/// It was written before the table existed, or by hand, and *nothing was
/// recorded* must not read as *nothing changed*. Free to get right and
/// impossible to notice getting wrong, which is why it is a test of its own.
#[test]
fn a_ledger_that_records_no_sources_is_not_believed() {
    let dir = a_program_and_a_package(
        "dependency-ledger-sourceless",
        &[("lib/src/main.nika", LIB), ("app/src/main.nika", APP)],
    );

    let mut shipped = nikaia::ledger_columns::ledger_empty();
    shipped.functions.insert(
        "hello".to_text(),
        nikaia::testing::contracts::FnContract {
            public: true,
            sync_claim: Sync::No,
            ..nikaia::testing::contracts::FnContract::empty()
        },
    );
    let rendered = nikaia_compiler::ledger_text::ledger_text(&shipped);
    assert!(!rendered.contains("[sources]"), "{rendered}");
    std::fs::write(dir.join("lib/nikaia.contracts"), rendered).expect("ship it");

    let program = Program::read_with(
        &dir.join("app/src/main.nika"),
        &depends_on(&dir.join("lib")),
    )
    .expect("the program reads");
    assert_eq!(
        program.contracts.functions["lib::hello"].sync_claim,
        Sync::Inferred
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// **An unreadable ledger is a slower build and not a failed one.**
///
/// It is a generated file; a person may have edited it and an older compiler may
/// have written it. The answer to both is the answer to a stale one — derive
/// this package again — and a build that stopped because a *cache* would not
/// parse would be the worse build.
#[test]
fn a_ledger_that_does_not_parse_is_derived_again_rather_than_refused() {
    let dir = a_program_and_a_package(
        "dependency-ledger-unreadable",
        &[("lib/src/main.nika", LIB), ("app/src/main.nika", APP)],
    );
    std::fs::write(dir.join("lib/nikaia.contracts"), "this is not a ledger\n").expect("ship it");

    let program = Program::read_with(
        &dir.join("app/src/main.nika"),
        &depends_on(&dir.join("lib")),
    )
    .expect("an unreadable ledger is not a failed build");
    assert_eq!(
        program.contracts.functions["lib::hello"].sync_claim,
        Sync::Inferred
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// The `[sources]` table survives the round trip, which `--locked` needs: it
/// compares bytes, so a table that rendered differently than it parsed would
/// fail a build that changed nothing. **It is the derivation record's and not
/// the contract's** (ADR-251 D1): the contract renders no hash.
#[test]
fn the_sources_table_renders_and_parses_back() {
    let mut ledger = nikaia::ledger_columns::ledger_empty();
    ledger.sources = BTreeMap::from([
        ("helper.nika".to_text(), String::from("a".repeat(64))),
        ("main.nika".to_text(), String::from("b".repeat(64))),
    ]);
    assert!(!nikaia_compiler::ledger_text::ledger_text(&ledger).contains("[sources]"));
    let rendered = nikaia_compiler::ledger_text::derived_text(&ledger);
    assert!(rendered.contains("[sources]"), "{rendered}");

    let read = nikaia_compiler::ledger::read(&rendered).expect("its own output parses");
    assert_eq!(read.sources, ledger.sources);
    assert_eq!(nikaia_compiler::ledger_text::derived_text(&read), rendered);

    // And a ledger that knows no sources renders exactly the file it always
    // rendered - `std`'s among them, whose Rust half has no `.nika` to hash.
    let bare = nikaia::ledger_columns::ledger_empty();
    assert!(!nikaia_compiler::ledger_text::ledger_text(&bare).contains("[sources]"));
    assert!(
        !nikaia_compiler::ledger_text::ledger_text(
            &nikaia_compiler::ledger::read(STD).expect("std's ledger parses")
        )
        .contains("[sources]")
    );
}

/// What `stale_against` answers, in the three shapes a package can move in.
#[test]
fn a_unit_that_moved_a_unit_that_arrived_and_a_unit_that_left() {
    let mut ledger = nikaia::ledger_columns::ledger_empty();
    ledger.sources = BTreeMap::from([
        ("main.nika".to_text(), String::from("a".repeat(64))),
        ("helper.nika".to_text(), String::from("b".repeat(64))),
    ]);

    assert!(nikaia_compiler::ledger_ops::stale_units(&ledger, &ledger.sources.clone()).is_empty());

    let changed = BTreeMap::from([
        ("main.nika".to_text(), String::from("c".repeat(64))),
        ("helper.nika".to_text(), String::from("b".repeat(64))),
    ]);
    assert_eq!(
        nikaia_compiler::ledger_ops::stale_units(&ledger, &changed),
        ["main.nika"]
    );

    let arrived = BTreeMap::from([
        ("main.nika".to_text(), String::from("a".repeat(64))),
        ("helper.nika".to_text(), String::from("b".repeat(64))),
        ("extra.nika".to_text(), String::from("d".repeat(64))),
    ]);
    assert_eq!(
        nikaia_compiler::ledger_ops::stale_units(&ledger, &arrived),
        ["extra.nika"]
    );

    // A file that left takes its entries with it, so it is as much a reason to
    // derive again as one that changed.
    let left = BTreeMap::from([("main.nika".to_text(), String::from("a".repeat(64)))]);
    assert_eq!(
        nikaia_compiler::ledger_ops::stale_units(&ledger, &left),
        ["helper.nika"]
    );
}

/// **A believed ledger hands over the package's own entries and nothing
/// further** ([ADR-286](../../../docs/specification/adr/adr-286.md) D21).
///
/// A library's ledger file is its build's record, so it carries its own
/// dependencies' entries under their names. A consumer absorbing those under
/// *its* name for the library produces `lib::c::Id` — a type nothing declares
/// and no program can write — and that is what a real diamond produced before
/// this filter existed, in `project.rs`'s own test.
#[test]
fn a_transitive_packages_entries_are_not_absorbed_with_its_parents() {
    let mut shipped = nikaia::ledger_columns::ledger_empty();
    shipped.functions.insert(
        "show".to_text(),
        nikaia::testing::contracts::FnContract::empty(),
    );
    shipped.functions.insert(
        "c::two".to_text(),
        nikaia::testing::contracts::FnContract::empty(),
    );
    shipped.types.insert(
        "Row".to_text(),
        nikaia::testing::contracts::TypeContract::empty(),
    );
    shipped.types.insert(
        "c::Id".to_text(),
        nikaia::testing::contracts::TypeContract::empty(),
    );

    let published =
        nikaia_compiler::ledger_ops::published_entries(&shipped, &BTreeSet::from(["c".to_text()]));
    assert!(published.functions.contains_key("show"));
    assert!(published.types.contains_key("Row"));
    assert!(!published.functions.contains_key("c::two"));
    assert!(!published.types.contains_key("c::Id"));

    // A `Type::method` key is not a package's, and losing it would take every
    // method of every type the package declares.
    let mut with_methods = nikaia::ledger_columns::ledger_empty();
    with_methods.functions.insert(
        "Row::new".to_text(),
        nikaia::testing::contracts::FnContract::empty(),
    );
    assert!(
        nikaia_compiler::ledger_ops::published_entries(
            &with_methods,
            &BTreeSet::from(["c".to_text()])
        )
        .functions
        .contains_key("Row::new")
    );
}
