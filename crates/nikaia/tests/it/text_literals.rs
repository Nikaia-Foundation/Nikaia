//! A text literal where a `String` is wanted is a `String`
//! ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md)).
//!
//! `"x"` is a view of static text, and until this record a view put where a
//! `String` was declared was refused until the program wrote `.to_text()` -
//! the refusal every newcomer met first, protecting nothing: the text is a
//! constant, so making a `String` of it is constructing a value, as `[1, 2]`
//! constructs the `Vec` it stands in.
//!
//! **Three halves, and the tests are split the same way.** Where the use keeps
//! the text (a field, an annotated `let`, a `return`, an argument the callee
//! keeps) the literal is constructed there (D2). Where the callee only reads it,
//! the parameter is a `&str` and the literal is handed over as it is, with no
//! allocation at all (D3). And a **view** of text the program has is still
//! refused - that is a copy, and a copy is written (ADR-text-representation-v2 D7).
//!
//! What the programs compute is `tests/language/src/text_literals.nika`; here
//! stay what the literal is lowered to, the refusals, and the callees that
//! print what they read.

use crate::common;
use nikaia::testing::contracts::LedgerOps;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::process::Command;

use nikaia::testing::emit::{Build, emit_program};
use nikaia::testing::parser::parse_to_ast;

fn lowered(source: &str) -> String {
    let parsed = parse_to_ast(source).expect("the source parses");
    emit_program(&parsed, Build::default())
        .expect("the source lowers")
        .rust
}

/// Compile the lowering and run it: the checker's answer and the emitter's
/// writing agree only if the language below accepts both at once.
fn ran(purpose: &str, source: &str) -> String {
    let rust = lowered(source);
    let dir = common::scratch_dir(&format!("text-literals-{purpose}"));
    let path = dir.join("program.rs");
    std::fs::write(&path, &rust).expect("write the Rust");
    let binary = dir.join("program");
    let compiled = common::compile(
        &path,
        &[
            "--crate-type",
            "bin",
            "-o",
            binary.to_str().expect("utf-8 path"),
        ],
    );
    assert!(
        compiled.status.success(),
        "{purpose} did not compile:\n{}\n--- emitted ---\n{rust}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let out = Command::new(&binary).output().expect("run it");
    assert!(
        out.status.success(),
        "{purpose} failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed = String::from_utf8_lossy(&out.stdout).to_text();
    std::fs::remove_dir_all(&dir).ok();
    printed
}

fn findings(source: &str) -> Vec<nikaia::testing::check::Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::testing::contracts::Ledger::infer(&parsed);
    let library = nikaia::testing::contracts::Ledger::parse(nikaia::testing::contracts::STD)
        .expect("std ships a ledger");
    nikaia::testing::check::check_program(
        &parsed,
        &own,
        &library,
        &std::collections::BTreeSet::new(),
    )
    .findings
    .into_iter()
    .filter(|f| f.code != "NK1261")
    .collect()
}

/// Every position that keeps what it is given, in one program.
#[test]
fn a_literal_is_a_string_wherever_one_is_kept() {
    let source = "struct Person {\n\
                      name: String,\n\
                      nick: String?,\n\
                  }\n\
                  fn keep(s: String) -> String { return s }\n\
                  fn label() -> String { return \"label\" }\n\
                  fn main() throws {\n\
                      let p = Person { name: \"Ada\", nick: \"A\" }\n\
                      let s: String = \"let\"\n\
                      let names: Vec[String] = [\"a\", \"b\", \"c\"]\n\
                      println(f\"{p.name} {p.nick ?? \"-\"} {s} {names.len()} {keep(\"kept\")} {label()}\")\n\
                  }\n";
    assert!(findings(source).is_empty(), "{:?}", findings(source));
    let rust = lowered(source);
    // Only literals flow into each position, so each holds the view of
    // static text (ADR-text-representation-v2 D29) and nothing is built.
    assert!(rust.contains("name: \"Ada\""), "{rust}");
    assert!(rust.contains("Some(\"A\")"), "{rust}");
    assert!(rust.contains("keep(\"kept\")"), "{rust}");
}

/// **A callee that only reads costs nothing** (D3): the parameter is a `&str`,
/// the literal goes in as it is, and a caller's `String` is lent to the same
/// declaration by the `&` the call already had.
#[test]
fn a_literal_handed_to_a_reader_is_not_allocated() {
    let source = "fn show(s: String) throws { println(s) }\n\
                  fn main() throws {\n\
                      let owned = f\"owned\"\n\
                      show(\"lent\")\n\
                      show(owned)\n\
                  }\n";
    let rust = lowered(source);
    assert!(rust.contains("fn show(s: &str)"), "{rust}");
    assert!(rust.contains("show(\"lent\")"), "{rust}");
    assert!(rust.contains("show(&owned)"), "{rust}");
    assert!(!rust.contains("String::from(\"lent\")"), "{rust}");
    assert_eq!(ran("reader", source).trim(), "lent\nowned");
}

/// A literal nobody asked to own stays what it was: a `let` with no annotation,
/// an argument to `println`, a comparison.
#[test]
fn a_literal_nobody_keeps_stays_a_view() {
    let source = "fn main() throws {\n\
                      let s = \"view\"\n\
                      if s == \"view\" { println(\"same\") }\n\
                  }\n";
    let rust = lowered(source);
    assert!(!rust.contains("String::from"), "{rust}");
}

/// **A view of text the program has is still refused where a published
/// variant's payload takes it and text of its own flows in too**: a
/// published field or result would be mixed (ADR-text-representation-v2 D22),
/// a payload keeps the kind it is written with. The help says how: that is a
/// copy, and a copy is written where it happens (ADR-text-representation-v2 D7).
#[test]
fn a_view_where_a_string_is_kept_is_refused_with_the_way_out() {
    let found = findings(
        "pub enum Person { Named(String) }\n\
         pub fn make(n: ref String) -> Person { return Person::Named(n) }\n\
         pub fn built() -> Person { return Person::Named(f\"x\") }\n",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].code, "NK1106");
    let help = found[0].help.clone().unwrap_or_default();
    assert!(help.contains(".clone()"), "{help}");
}

/// **A list a view goes into is a list of views** (ADR-text-representation-v2): the literal
/// beside it is a view of static text, so nothing is constructed and nothing
/// copied - the refusal this used to be is gone.
#[test]
fn a_list_with_a_view_in_it_is_a_list_of_views() {
    let source = "fn names(n: ref String) -> Vec[String] {\n\
                      let all: Vec[String] = [\"a\", n]\n\
                      return all\n\
                  }\n\
                  fn main() throws { println(names(\"b\").len()) }\n";
    assert!(findings(source).is_empty(), "{:?}", findings(source));
    let rust = lowered(source);
    assert!(!rust.contains("String::from"), "{rust}");
}

/// **A literal takes its neighbours' text**: in a list that already holds text
/// of its own, and in an `if` or a `match` whose other arms are `String`. A list
/// holds one type and a choice hands back one, so the literal has no other
/// answer - and nothing here is copied, because a literal is not text the
/// program had.
#[test]
fn a_literal_beside_text_of_its_own_becomes_it() {
    let source = "fn name_or(c: bool, name: String) -> String {\n\
                      if c { name } else { \"anonymous\" }\n\
                  }\n\
                  fn pick(n: i64, name: String) -> String {\n\
                      let s = match n {\n\
                          0 => \"zero\"\n\
                          1 => name\n\
                          else => f\"many {n}\"\n\
                      }\n\
                      return s\n\
                  }\n\
                  fn main() throws {\n\
                      let n = 3\n\
                      let names = [\"a\", f\"c{n}\"]\n\
                      println(f\"{names.len()} {name_or(false, f\"ada\")} {pick(0, f\"ada\")} {pick(1, f\"ada\")} {pick(5, f\"ada\")}\")\n\
                  }\n";
    assert!(findings(source).is_empty(), "{:?}", findings(source));
    let rust = lowered(source);
    assert!(
        rust.contains("List::from_array_in([String::from(\"a\")"),
        "{rust}"
    );
}

/// **A view handed to a `String` the callee only reads is lent as it is**
/// ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D11). The parameter is
/// a `&str` below, so `.clone()` there asked for a copy nothing would keep.
#[test]
fn a_view_handed_to_a_reader_needs_no_copy() {
    let source = "fn show(s: String) throws { println(s) }\n\
                  fn relay(city: ref String) throws { show(city) }\n\
                  fn main() throws { relay(\"Hamburg\") }\n";
    assert!(findings(source).is_empty(), "{:?}", findings(source));
    let rust = lowered(source);
    assert!(rust.contains("show(city)"), "{rust}");
    assert_eq!(ran("relay", source).trim(), "Hamburg");
}

/// The refusal that stays says **why**, for the case it is (ADR-text-representation-v2 D25):
/// whose text it is, what keeps it, and what a copy the compiler made on its
/// own would cost.
#[test]
fn a_kept_view_is_explained_for_the_case_it_is() {
    let notes = |source: &str| {
        let found = findings(source);
        assert_eq!(found.len(), 1, "{found:?}");
        (
            found[0].notes.join("\n"),
            found[0].help.clone().unwrap_or_default(),
        )
    };

    // A parameter: the caller's text, and the answer that copies nothing.
    // A published variant's payload, with text of its own flowing in too, so
    // it stays text of its own (a published field would be mixed,
    // ADR-text-representation-v2 D22).
    let (why, help) = notes(
        "pub enum Person { Named(String) }\n\
         pub fn make(n: ref String) -> Person { return Person::Named(n) }\n\
         pub fn built() -> Person { return Person::Named(f\"x\") }\n",
    );
    assert!(why.contains("the text belongs to the caller"), "{why}");
    assert!(why.contains("`Person::Named` keeps its part"), "{why}");
    // And what a copy made on the compiler's own would cost.
    assert!(
        why.contains("a copy costs as much as the text is long"),
        "{why}"
    );
    assert!(help.contains("Declare `n: String`"), "{help}");
    assert!(help.contains("n.clone()"), "{help}");

    // (A name bound to a literal is no longer a case of its own: wherever it
    // is kept as text of its own, the binding is declared `String` for it -
    // ADR-text-representation-v2 D17, ADR-text-representation-v2.)

    // Any other view: it points into something that stays.
    let (why, help) = notes(
        "pub enum Person { Named(String) }\n\
         pub fn make(n: ref String) -> Person { return Person::Named(n.trim()) }\n\
         pub fn built() -> Person { return Person::Named(f\"x\") }\n",
    );
    assert!(
        why.contains("it points into text that something else owns"),
        "{why}"
    );
    assert!(help.contains(".clone()"), "{help}");
}

/// **An `if` or a `match` of literals is static text too** (#441, ADR-text-representation-v2
/// D17), and the rule holds in a program that writes `String` nowhere but in a
/// list's type: kept, each is declared `String`; only looked at, it stays a
/// view.
#[test]
fn a_branch_of_literals_kept_is_declared_string_and_one_looked_at_is_not() {
    let source = "fn look(s: ref String) -> i64 {\n\
         \x20   return s.bytes.len()\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   let k = 3\n\
         \x20   let mut xs: Vec[String] = Vec()\n\
         \x20   let n = \"ada\"\n\
         \x20   xs.push(n)\n\
         \x20   let q = if k > 1 { \"x\" } else { \"y\" }\n\
         \x20   xs.push(q)\n\
         \x20   let r = match k {\n\
         \x20       1 => \"one\",\n\
         \x20       else => \"many\",\n\
         \x20   }\n\
         \x20   xs.push(r)\n\
         \x20   let v = if k > 1 { \"only\" } else { \"viewed\" }\n\
         \x20   println(f\"{xs.len()} {xs[1]} {xs[2]} {look(v)}\")\n\
         }\n";
    let found = findings(source);
    assert!(found.is_empty(), "{found:#?}");
    let rust = lowered(source);
    // The list only literals flow into holds views of static text
    // (ADR-text-representation-v2 D29), so neither branch is built.
    assert!(rust.contains("let mut xs: Vec<&'static str>"), "{rust}");
    assert!(rust.contains("let q = if"), "{rust}");
    assert!(rust.contains("let r = match"), "{rust}");
    assert!(rust.contains("let v = if"), "{rust}");
}

/// A text literal handed to a `String` option is a `String`, as it is at a
/// parameter (ADR-text-representation-v2 D4): the guide's `greet` example.
#[test]
fn a_literal_handed_to_a_string_option_is_one() {
    let source = "fn greet(name: String; greeting: String = \"Hello\") -> String {\n\
                      return f\"{greeting}, {name}!\"\n\
                  }\n\
                  fn main() throws {\n\
                      println(greet(\"Nika\"))\n\
                      println(greet(\"Nika\"; greeting: \"Hallo\"))\n\
                  }\n";
    assert!(findings(source).is_empty(), "{:?}", findings(source));
    assert_eq!(ran("option", source), "Hello, Nika!\nHallo, Nika!\n");
}

/// **A published result stays text of its own, also a list handed back whole
/// from a call** (ADR-text-representation-v2 D22, D29): `all` hands back `names()`, linked to it
/// and not flowed into, and was lowered to `Vec<&'static str>` - a published
/// position holding views. Both lists are text of their own, and the literals
/// are built; the single `String` beside it was always right.
#[test]
fn a_published_list_handed_back_from_a_call_is_text_of_its_own() {
    let source = "fn names() -> Vec[String] {\n\
         \x20   return [\"a\", \"b\"]\n\
         }\n\
         \n\
         pub fn all() -> Vec[String] {\n\
         \x20   return names()\n\
         }\n\
         \n\
         fn first() -> String {\n\
         \x20   return \"x\"\n\
         }\n\
         \n\
         pub fn one() -> String {\n\
         \x20   return first()\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   println(f\"{all().len()} {all()[1]} {one()}\")\n\
         }\n";
    let found = findings(source);
    assert!(found.is_empty(), "{found:#?}");
    let rust = lowered(source);
    assert!(rust.contains("pub fn all() -> Vec<String>"), "{rust}");
    assert!(rust.contains("fn names() -> Vec<String>"), "{rust}");
    assert!(rust.contains("pub fn one() -> String"), "{rust}");
    assert_eq!(ran("published-list", source), "2 b x\n");
}
