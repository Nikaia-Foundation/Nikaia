//! **A view handed back is handed back silently**
//! ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md) D23-D24, #442): a
//! view of what a function owns moves it into the caller's keep, and a view
//! of a parameter borrows from the caller's argument - an argument made in the
//! call going into the caller's keep. Each of these reached `rustc` before.
//!
//! What the programs compute is `tests/language/src/views_handed_back.nika`;
//! this file keeps the refusal and what `--tethers` reports.

use nikaia::testing::contracts::STD;
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn findings(source: &str) -> Vec<nikaia::testing::check::Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let library = nikaia_compiler::ledger::read(STD).expect("std ships a ledger");
    nikaia::testing::check::check(&parsed, &own, &library)
        .findings
        .into_iter()
        .filter(|f| f.code != "NK1261")
        .collect()
}

const OWNED: &str = "\
fn d() -> ref String {
    let s: String = f\"x\"
    return ref s
}

fn main() throws {
    println(d())
}
";

const PARAMETERS: &str = "\
struct Row {
    name: String,
}

fn e(t: String) -> ref String {
    return ref t
}

fn c(row: Row) -> ref String {
    return ref row.name
}

fn first(a: String, b: String) -> ref String {
    if a.len() > b.len() {
        return ref a
    }
    return ref b
}

fn label(a: String, b: String) -> ref String {
    if a == b {
        return \"same\"
    }
    return \"other\"
}

fn main() throws {
    let t: String = f\"y\"
    let row = Row { name: f\"z\" }
    println(f\"{e(t)} {c(row)} {first(\"long\", \"x\")} {label(\"a\", \"b\")}\")
}
";

/// **Step 4**: `--tethers` names the keep, and what a borrowed result borrows
/// from.
#[test]
fn tethers_names_the_keep() {
    let report = |source: &str| {
        let parsed = parse_to_ast(source).expect("the source parses");
        let ledger = nikaia::contracts::infer(&parsed);
        nikaia::testing::contracts::tether::report(&parsed, &ledger)
    };
    let owned = report(OWNED);
    assert!(
        owned.contains("`s` lives in `main`'s keep: handed back by `d`"),
        "{owned}"
    );
    let parameters = report(PARAMETERS);
    assert!(
        parameters.contains("borrowed  `<result>` - from the caller's argument for `row`"),
        "{parameters}"
    );
}

/// **Step 5**: `NK1104`'s help is the way out, and following it is a program
/// (that it runs is `tests/language/src/views_handed_back.nika`). The text is
/// a local's: a `String` parameter the result points into is lent, and
/// handing it back is already a program (ADR-text-representation-v2 D5, #654).
#[test]
fn following_nk1104s_help_is_a_program() {
    let refused = "\
fn d() -> ref String {
    let s: String = f\"x\"
    return s
}

fn main() throws {
    println(d())
}
";
    let found = findings(refused);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code, "NK1104");
    assert_eq!(
        found[0].help.as_deref(),
        Some(
            "Write `String` without `ref` in the declaration: text of its own is lent wherever a view suffices."
        )
    );
    let followed = refused.replace("-> ref String", "-> String");
    assert!(findings(&followed).is_empty(), "{followed}");
}

/// **An argument made in the call whose view is handed on** (#493): the view
/// leaves `g` through its result, so the argument goes into the keep `g` is
/// given and `main` declares it beside the call - it was *cannot return value
/// referencing local variable*.
#[test]
fn an_argument_made_in_the_call_handed_on_lives_in_the_callers_keep() {
    let source = "\
fn e(t: String) -> ref String {
    return ref t
}

fn g() -> ref String {
    return e(f\"y\")
}

fn main() throws {
    println(g())
}
";
    let parsed = parse_to_ast(source).expect("the source parses");
    let report =
        nikaia::testing::contracts::tether::report(&parsed, &nikaia::contracts::infer(&parsed));
    assert!(
        report.contains(
            "argument 1 made in the call to `e` lives in the caller's keep, because views of it leave this function"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "argument 1 made in the call to `e` lives in `main`'s keep: handed back by `g`"
        ),
        "{report}"
    );
}
