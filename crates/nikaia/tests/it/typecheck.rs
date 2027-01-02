//! The type checker (ADR-024).
//!
//! Two halves, and the first is the one that decides whether the tool is worth
//! running: **every program in the repository must produce no findings.** A
//! checker that reports something about correct code is worse than none, so the
//! corpus is the guard and the deliberately-wrong programs below are the proof
//! that the guard is not passing because the checker is asleep.

use crate::common;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::PathBuf;

use nikaia::testing::check::{self, Finding, Severity};
use nikaia::testing::contracts::STD;
use nikaia::testing::parser::parse_to_ast;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn findings(source: &str) -> Vec<Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let library = nikaia_compiler::ledger::read(STD).expect("std's shipped ledger parses");
    check::check(&parsed, &own, &library)
        .findings
        .into_iter()
        .filter(|f| f.code != "NK1261")
        .collect()
}

/// The one finding a source is written to produce, with its code.
fn one(source: &str) -> (String, String) {
    let found = findings(source);
    assert_eq!(
        found.len(),
        1,
        "expected exactly one finding, got {:#?}",
        found.iter().map(|f| &f.message).collect::<Vec<_>>()
    );
    (found[0].code.to_text(), found[0].message.clone())
}

// --- the guard ---------------------------------------------------------------

/// Every `.nika` in the repository is checked, and none of them has anything
/// wrong with it.
///
/// This is the test that keeps the checker honest. `Ty::Unknown` exists so that
/// the checker says nothing where it knows nothing; the way to find out whether
/// that discipline held is to run it over every program there is.
#[test]
fn no_program_in_the_repository_has_a_type_error() {
    let library = nikaia_compiler::ledger::read(STD).expect("std's shipped ledger parses");
    let mut checked = 0;
    let mut reported = String::new();

    for dir in ["examples", "crates/nikaia-std/src"] {
        let dir = repo_root().join(dir);
        let nika = |dir: &std::path::Path| -> Vec<PathBuf> {
            std::fs::read_dir(dir)
                .map(|entries| {
                    entries
                        .map(|entry| entry.expect("dir entry").path())
                        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("nika"))
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut paths: Vec<PathBuf> = nika(&dir);
        assert!(!paths.is_empty(), "nothing to check in {}", dir.display());
        // **An example that is a package of one file** is checked as one
        // (ADR-testing-v1 D4 moved eight of them into packages). A package of several
        // is checked with its siblings by the test that builds it; alone, one
        // of its files names types another declares.
        for entry in std::fs::read_dir(&dir).expect("read the directory") {
            let src = entry.expect("dir entry").path().join("src");
            if let [only] = nika(&src).as_slice() {
                paths.push(only.clone());
            }
        }
        paths.sort();

        for path in paths {
            let source = std::fs::read_to_string(&path).expect("read the program");
            let parsed = parse_to_ast(&source)
                .unwrap_or_else(|e| panic!("{} does not parse: {e}", path.display()));
            let name = path.display().to_text();
            // **`examples/fortunes` is written at specification level**
            // (`examples.rs`'s `SPECIFICATION_LEVEL`): `postgres::connect` and
            // `http::Server::new()` are not built, so their types are `NK1245`,
            // and #105's to build.
            if name.ends_with("fortunes/src/main.nika") {
                checked += 1;
                continue;
            }
            // **A library's entry points are `NK1238` to a check that has no
            // manifest** (ADR-284 D4): the build drops it where `[build]` says
            // `artifact = "c-library"`, and this harness reads the file alone.
            let a_library = path
                .ancestors()
                .map(|dir| dir.join("nikaia.toml"))
                .find(|manifest| manifest.is_file())
                .and_then(|manifest| std::fs::read_to_string(manifest).ok())
                .is_some_and(|manifest| manifest.contains("artifact = \"c-library\""));
            // A raw sink the package's manifest admits under `[allow]` is no
            // refusal (ADR-raw-sinks-1 D4, D6): this harness does not read it.
            let admits_paths = path
                .ancestors()
                .map(|dir| dir.join("nikaia.toml"))
                .find_map(|manifest| std::fs::read_to_string(manifest).ok())
                .is_some_and(|text| text.contains("untrusted-paths-read"));
            for finding in common::corpus_findings(&path, &parsed, &library)
                .into_iter()
                .filter(|finding| !(a_library && finding.code == "NK1238"))
                .filter(|finding| !(admits_paths && finding.code == "NK1308"))
                // A warning is not a type error (`NK1261` and the rest).
                .filter(|finding| finding.severity != check::Severity::Warning)
            {
                reported.push_str(&nikaia::testing::diagnostics::render_finding(
                    &finding, &name, &source,
                ));
            }
            checked += 1;
        }
    }

    assert!(checked >= 8, "only {checked} programs were checked");
    assert!(reported.is_empty(), "the corpus is not clean:\n{reported}");
}

/// **A file of a project with packages is checked with them** (#679), as
/// `nikaia build` checks it. `hello-http`'s `serve(at: String)` hands `at` to
/// `http::listen`, which lends it; alone the call is an unknown callee, which
/// keeps what it is handed (ADR-views-v5 D2 fails closed), and the lambda that
/// calls `serve(at, ...)` again on every restart was refused with `NK2105`.
#[test]
fn a_package_file_is_checked_with_the_packages_it_uses() {
    let path = repo_root().join("examples/hello-http/src/main.nika");
    let source = std::fs::read_to_string(&path).expect("read the program");
    let parsed = parse_to_ast(&source).expect("it parses");
    let library = nikaia_compiler::ledger::read(STD).expect("std's shipped ledger parses");
    let codes = |findings: Vec<Finding>| -> Vec<String> {
        findings
            .into_iter()
            .filter(|f| f.severity != Severity::Warning)
            .map(|f| f.code)
            .collect()
    };
    let with = codes(common::corpus_findings(&path, &parsed, &library));
    assert!(with.is_empty(), "with `http`: {with:?}");
    let alone = codes(check::check(&parsed, &nikaia::contracts::infer(&parsed), &library).findings);
    assert!(
        alone.iter().any(|code| code == "NK2105"),
        "alone, `http::listen` keeps `at`: {alone:?}"
    );
}

// --- what it catches ---------------------------------------------------------

/// A call that passes the wrong number of arguments, answered from this
/// program's own contracts.
#[test]
fn a_call_with_too_few_arguments_is_reported() {
    let (code, message) = one("fn add(a: i32, b: i32) -> i32 { return a + b }\n\
         fn main() { let n = add(1) }");
    assert_eq!(code, "NK1101");
    assert_eq!(message, "`add` takes 2 arguments, but you passed 1.");
}

/// …and one answered from `std`'s shipped ledger, which is what makes the
/// ledger worth shipping (Part III, 13.5).
#[test]
fn a_call_into_std_is_checked_against_the_shipped_ledger() {
    let (code, message) =
        one("use std::io\n\nfn main() throws { let text = io::read_to_string(\"x\") }");
    assert_eq!(code, "NK1101");
    assert_eq!(
        message,
        "`io::read_to_string` takes 0 arguments, but you passed 1."
    );
    assert_eq!(
        findings("use std::io\n\nfn main() throws { let text = io::read_to_string(\"x\") }")[0]
            .help
            .as_deref(),
        Some("Call it without arguments: `io::read_to_string()`.")
    );
}

/// An argument of the wrong type, with the name the callee gave it.
#[test]
fn an_argument_of_the_wrong_type_is_reported() {
    // A **view** and not a literal: a literal handed to a `String` is one
    // (ADR-text-representation-v2 D4). And a parameter the body keeps in a list: one only handed
    // back would be lent (#678).
    let (code, message) = one(
        "pub fn greet(who: String) -> Vec[String] { return [who] }\n\
         pub fn hello(w: ref String) -> Vec[String] { return greet(w) }\n\
         pub fn world() -> Vec[String] { return greet(f\"world\") }",
    );
    assert_eq!(code, "NK1102");
    assert_eq!(
        message,
        "`greet` expects `who` to be a `String` of its own, but you're passing a view of a `String`."
    );
}

/// A `let` that says one thing and is given another.
#[test]
fn a_let_annotation_that_disagrees_is_reported() {
    let (code, message) = one("fn main() { let n: i32 = 'x' }");
    assert_eq!(code, "NK1103");
    assert_eq!(
        message,
        "This value is `scalar`, but the `let` declares `i32`."
    );
}

/// A `return` that does not hand back what the function declared.
#[test]
fn a_return_of_the_wrong_type_is_reported() {
    let (code, message) = one("fn width() -> i32 { return \"wide\" }");
    assert_eq!(code, "NK1104");
    assert_eq!(
        message,
        "You're returning a view of a `String`, but the function is declared to return `i32`."
    );
}

/// The last expression of a body is what the function hands back, so it
/// answers to the declared type exactly as a `return` does.
#[test]
fn a_tail_expression_of_the_wrong_type_is_reported() {
    let (code, _) = one("fn label(name: ref String) -> i32 {\n\
         \x20   name\n\
         }");
    assert_eq!(code, "NK1104");
}

/// An assignment of the wrong type.
#[test]
fn an_assignment_of_the_wrong_type_is_reported() {
    let (code, message) = one("fn main() {\n\
         \x20   let mut n: i32 = 0\n\
         \x20   n = 'x'\n\
         }");
    assert_eq!(code, "NK1105");
    assert_eq!(
        message,
        "You're assigning `scalar` to something that holds `i32`."
    );
}

/// A struct literal whose field is given the wrong type.
#[test]
fn a_struct_field_of_the_wrong_type_is_reported() {
    // Not a view beside text of its own: a published field both kinds flow
    // into is mixed, and takes either (ADR-text-representation-v2 D22).
    let (code, message) = one("pub struct Reading { pub name: String, pub temp: i32 }\n\
         pub fn read(city: String) -> Reading { return Reading { name: city, temp: true } }");
    assert_eq!(code, "NK1106");
    assert_eq!(
        message,
        "`Reading.temp` holds `i32`, but you're giving it `bool`."
    );
}

/// A field that is not there, with the one that was probably meant.
#[test]
fn a_field_that_does_not_exist_is_reported() {
    let (code, message) = one("struct Reading { name: ref String, temp: i32 }\n\
         fn label(r: ref Reading) -> ref String { return r.nmae }");
    assert_eq!(code, "NK1107");
    assert_eq!(message, "`Reading` has no field called `nmae`.");
    assert_eq!(
        findings(
            "struct Reading { name: ref String, temp: i32 }\n\
                  fn label(r: ref Reading) -> ref String { return r.nmae }"
        )[0]
        .help
        .as_deref(),
        Some("Did you mean `name`?")
    );
}

/// …and one in a struct literal, which is the same mistake in the other place.
#[test]
fn a_field_that_does_not_exist_in_a_literal_is_reported() {
    let (code, message) = one("struct Reading { name: ref String }\n\
         fn main() { let r = Reading { nmae: \"Hamburg\" } }");
    assert_eq!(code, "NK1107");
    assert_eq!(message, "`Reading` has no field called `nmae`.");
}

/// A `while` decides on a `bool` too, and says which loop it is about.
#[test]
fn a_while_condition_that_is_not_a_bool_is_reported() {
    let (code, message) = one("fn main() {\n\
         \x20   let name = \"Hamburg\"\n\
         \x20   while name { }\n\
         }");
    assert_eq!(code, "NK1108");
    assert_eq!(
        message,
        "A condition has to be `true` or `false`, but this is a view of a `String`."
    );
    assert_eq!(
        findings(
            "fn main() {\n\
             \x20   let name = \"Hamburg\"\n\
             \x20   while name { }\n\
             }"
        )[0]
        .notes[0],
        "A `while` loop repeats while a `bool` is `true`."
    );
}

/// A condition that is not a `bool`.
#[test]
fn a_condition_that_is_not_a_bool_is_reported() {
    let (code, message) = one("fn main() {\n\
         \x20   let name = \"Hamburg\"\n\
         \x20   if name { }\n\
         }");
    assert_eq!(code, "NK1108");
    assert_eq!(
        message,
        "A condition has to be `true` or `false`, but this is a view of a `String`."
    );
}

/// A grammar's action builds the rule's value, so it answers to the rule's
/// declared type - and a struct literal in one is checked like any other.
#[test]
fn a_grammar_action_is_checked_against_its_rule() {
    let (code, message) = one("struct Reading { name: ref String, temp: i32 }\n\
         grammar Measurements {\n\
         \x20   rule LINE -> Reading = name:until(\";\") \";\" temp:dec[i32](digit+)\n\
         \x20       -> { Reading { nmae: name, temp: temp } }\n\
         }");
    assert_eq!(code, "NK1107");
    assert_eq!(message, "`Reading` has no field called `nmae`.");
}

/// **A run of digits is text** (Part II 10.8, #491): what `x:digit+` binds is
/// a `ref String`, and an action that hands it back where the rule says `i32`
/// is told so.
#[test]
fn a_run_of_digits_binds_text() {
    let (code, message) = one("grammar Numbers {\n\
         \x20   rule N -> i32 = x:digit+ -> { x }\n\
         }");
    assert_eq!(code, "NK1104");
    assert_eq!(
        message,
        "This action builds a view of a `String`, but its rule returns `i32`."
    );
}

/// …and an action that builds something else entirely.
#[test]
fn a_grammar_action_of_the_wrong_type_is_reported() {
    let (code, message) = one("grammar Measurements {\n\
         \x20   rule COUNT -> i32 = s:until(\";\") -> { \"one\" }\n\
         }");
    assert_eq!(code, "NK1104");
    assert_eq!(
        message,
        "This action builds a view of a `String`, but its rule returns `i32`."
    );
}

/// A `for` over a list whose element type is written down binds that type.
#[test]
fn a_loop_binds_the_element_type_of_a_list() {
    let (code, message) = one("struct Row { id: i32 }\n\
         fn count(rows: Vec[Row]) {\n\
         \x20   for row in rows { let n: i32 = row.idd }\n\
         }");
    assert_eq!(code, "NK1107");
    assert_eq!(message, "`Row` has no field called `idd`.");
}

// --- the subject ; config protocol (Kap 5.1) ---------------------------------

/// An option the callee does not have, with the one that was probably meant.
#[test]
fn an_option_that_does_not_exist_is_reported() {
    let (code, message) = one("fn request(url: ref String; timeout: i32 = 30) { }\n\
         fn main() { request(\"x\"; timout: 5) }");
    assert_eq!(code, "NK1109");
    assert_eq!(message, "`request` has no option called `timout`.");
    assert_eq!(
        findings(
            "fn request(url: ref String; timeout: i32 = 30) { }\n\
             fn main() { request(\"x\"; timout: 5) }"
        )[0]
        .help
        .as_deref(),
        Some("Did you mean `timeout`?")
    );
}

/// …and one passed to a function that has no `;` at all.
#[test]
fn an_option_on_a_function_that_takes_none_is_reported() {
    let (code, _) = one("fn plain(a: i32) { }\n\
         fn main() { plain(1; loud: true) }");
    assert_eq!(code, "NK1109");
}

/// An option is checked by type like anything else.
#[test]
fn an_option_of_the_wrong_type_is_reported() {
    let (code, message) = one("fn request(url: ref String; timeout: i32 = 30) { }\n\
         fn main() { request(\"x\"; timeout: \"soon\") }");
    assert_eq!(code, "NK1106");
    assert_eq!(
        message,
        "The option `timeout` of `request` takes `i32`, but you're passing a view of a `String`."
    );
}

/// Options do not count towards the arity: leaving every one of them out is
/// what a default is for.
#[test]
fn options_are_not_counted_as_arguments() {
    assert!(
        findings(
            "fn request(url: ref String; timeout: i32 = 30, method: ref String = \"GET\") { }\n\
         fn main() {\n\
         \x20   request(\"x\")\n\
         \x20   request(\"x\"; timeout: 5)\n\
         \x20   request(\"x\"; method: \"POST\", timeout: 5)\n\
         }"
        )
        .is_empty()
    );
}

/// `std`'s options are read from the ledger it ships, like everything else.
#[test]
fn an_option_of_a_library_function_is_checked_from_its_ledger() {
    assert!(
        findings("use std::fs\n\nfn main() throws { fs::write(\"o\", fs::Root::Anywhere, \"x\"; append: true) }")
            .is_empty()
    );

    let (code, message) = one(
        "use std::fs\n\nfn main() throws { fs::write(\"o\", fs::Root::Anywhere, \"x\"; apend: true) }",
    );
    assert_eq!(code, "NK1109");
    assert_eq!(message, "`fs::write` has no option called `apend`.");
}

/// An interpolated string is a `format!` in the emitted Rust, and a `format!`
/// is a `String`. Two spellings in Nikaia, two types below - and the checker
/// follows the lowering rather than the syntax.
#[test]
fn an_interpolated_string_is_a_string_and_a_plain_one_is_a_view() {
    assert!(findings("fn label(n: i32) -> String { return f\"{n} rows\" }").is_empty());

    let (code, message) = one("fn label(n: i32) -> ref String { return f\"{n} rows\" }");
    assert_eq!(code, "NK1104");
    assert_eq!(
        message,
        "You're returning a `String` of its own, but the function is declared to return a view of a `String`."
    );
}

// --- what a literal hides ----------------------------------------------------

/// A hole is Nikaia source, and it is checked like Nikaia source.
///
/// The same mistake was caught outside a hole and passed silently inside one,
/// which is worth a test of its own: `println("{…}")` is the most-written
/// syntax in the language, so the blind spot covered most of what people type.
#[test]
fn a_hole_in_a_string_is_checked_like_anything_else() {
    let outside = one("fn add(a: i32, b: i32) -> i32 { return a + b }\n\
         fn main() { let n = add(1) }");
    let inside = one("fn add(a: i32, b: i32) -> i32 { return a + b }\n\
         fn main() throws { println(f\"{add(1)}\") }");
    assert_eq!(
        inside, outside,
        "a hole is checked differently from a statement"
    );
    assert_eq!(inside.0, "NK1101");
}

/// …and a template's holes too (ADR-017), which reach the emitter the same way.
#[test]
fn a_hole_in_a_template_is_checked_too() {
    let (code, _) = one("use html\n\
         fn add(a: i32, b: i32) -> i32 { return a + b }\n\
         fn page() -> String {\n\
         \x20   return dsl html {\n\
         \x20       <p>{add(1)}</p>\n\
         \x20   } eod\n\
         }");
    assert_eq!(code, "NK1101");
}

/// A hole that does not parse is the **parser's** to report, at its place
/// ([ADR-309](../../../docs/specification/adr/adr-309.md) D8): nothing reaches
/// the checker that the grammar did not accept, so it never has to guess.
#[test]
fn a_hole_that_does_not_parse_is_not_the_checkers_business() {
    let refused = parse_to_ast("fn main() { println(f\"{let}\") }")
        .expect_err("a broken hole is a parse error");
    let finding = nikaia::testing::diagnostics::refused_finding(&refused)
        .expect("a parse error carries its finding");
    // `{let}`: the `let` is the twenty-fourth byte, where the hole's expression
    // should have started.
    assert_eq!(finding.span.start, 23, "{finding:?}");
}

// --- a loop whose step can fail (ADR-loop-failure-v2) ------------------------------------

/// `NK2701`: a turn of the loop reads, a read can fail, and the function does
/// not say so.
///
/// The rule is Part I 6.4's, stated generally: an implicit call that can fail
/// fails the enclosing function, and the compiler makes you declare it.
#[test]
fn a_loop_that_can_fail_in_a_function_that_does_not_say_so_is_reported() {
    let (code, message) = one("use std::io\n\nfn count() -> i64 {\n\
         \x20   let mut n = 0\n\
         \x20   for line in io::lines() { n += 1 }\n\
         \x20   return n\n\
         }");
    assert_eq!(code, "NK2701");
    assert_eq!(
        message,
        "This function can fail, because a turn of this loop can fail."
    );
}

/// …and nothing at all once it does.
#[test]
fn a_loop_that_can_fail_is_fine_where_the_failure_may_leave() {
    assert!(
        findings(
            "use std::io\n\nfn count() -> i64 throws {\n\
         \x20   let mut n = 0\n\
         \x20   for line in io::lines() { n += 1 }\n\
         \x20   return n\n\
         }"
        )
        .is_empty()
    );
}

/// The stream may be named first, and it is the same loop.
///
/// ADR-loop-failure-v2 D7: this is why the emitter asks the type checker rather than
/// matching on the name `io::lines` - the name is not there to match.
#[test]
fn naming_the_stream_first_does_not_hide_it() {
    let (code, _) = one("use std::io\n\nfn count() -> i64 {\n\
         \x20   let stream = io::lines()\n\
         \x20   let mut n = 0\n\
         \x20   for line in stream { n += 1 }\n\
         \x20   return n\n\
         }");
    assert_eq!(code, "NK2701");
}

/// A stream of pairs does not exist in `std`, and unwrapping a failure while
/// also taking a pair apart is a shape to design rather than to guess at.
#[test]
fn a_fallible_loop_binds_one_name() {
    let (code, message) = one("use std::io\n\nfn count() throws {\n\
         \x20   for (a, b) in io::lines() { }\n\
         }");
    assert_eq!(code, "NK2701");
    // **The type is described rather than named**, because
    // [ADR-105](../../../docs/specification/adr/adr-105.md) D4 says a program
    // cannot write `Seq[String]`: a message that names a spelling its reader has
    // no way to type is the shape Part III C.1 is about. It said `Lines` while
    // `io::lines()` handed back a named type.
    assert_eq!(
        message,
        "A `for` over a sequence of `String` gives one value at a time, but you're binding 2."
    );
}

/// An ordinary loop is not touched by any of this.
#[test]
fn a_loop_over_something_that_cannot_fail_says_nothing() {
    assert!(
        findings(
            "fn count(xs: Vec[i32]) -> i64 {\n\
         \x20   let mut n = 0\n\
         \x20   for x in xs { n += 1 }\n\
         \x20   for i in 0..<10 { n += 1 }\n\
         \x20   return n\n\
         }"
        )
        .is_empty()
    );
}

// --- what it deliberately does not catch -------------------------------------

/// **A method `std` does not write down is `NK1171`** (ADR-286 D36, #509).
///
/// This was `Unknown` doing its job: `insert_str` is Rust's and no ledger names
/// it, and the call said nothing and was answered by the language below. What
/// is written down is what can be called; a type whose members the compiler
/// has read refuses one it does not have.
#[test]
fn a_method_nobody_wrote_down_is_refused() {
    // **The name is `common::UNDESCRIBED_METHOD`'s**, which is where this
    // repository keeps *"no ledger describes this"* — see the reason there.
    // It said nothing until ADR-286 D36 (#509): a member a known type does not
    // have is `NK1171`, also where Rust has it.
    let found = findings(&format!(
        "fn main() {{\n\
     \x20   let mut out = String()\n\
     \x20   out.{}(0, \"a\", \"b\")\n\
     }}",
        common::UNDESCRIBED_METHOD
    ));
    assert!(found.len() == 1 && found[0].code == "NK1171", "{found:#?}");
}

/// A bare number fits every numeric type, as it does in the language below.
/// Committing a literal to one would make `add(3)` wrong wherever the parameter
/// is not that one.
#[test]
fn an_integer_literal_fits_any_numeric_parameter() {
    assert!(
        findings(
            "fn small(a: i32) { }\n\
         fn big(a: u64) { }\n\
         fn main() { small(3)\nbig(3) }"
        )
        .is_empty()
    );
}

/// A generic parameter is a name that stands for a type rather than being one,
/// so nothing is claimed about it.
#[test]
fn a_generic_parameter_is_not_a_type() {
    assert!(
        findings(
            "fn first[T](xs: T) -> T { return xs }\n\
         fn main() { let n: i32 = first(1) }"
        )
        .is_empty()
    );
}

/// A type whose **fields** are not written down anywhere has a field nobody
/// can look up, and a value of no known type is refused
/// ([ADR-286](../../../docs/specification/adr/adr-286.md) D41, #497). It said
/// nothing until failing closed was switched on.
///
/// The receiver is a type `std` publishes and whose fields its ledger does not
/// record: the type resolves, the field cannot be looked up, and that is the
/// refusal.
#[test]
fn a_field_of_an_unknown_type_is_refused() {
    let (code, message) =
        one("use std::fs\n\nfn label(r: ref fs::Mapped) -> ref String { return r.nmae }");
    assert_eq!(code, "NK1245");
    assert_eq!(message, "The compiler can't tell what type `r.nmae` is.");
}

/// `for (a, b) in rows` over a list of structs takes apart what is no tuple:
/// `NK1283` (#704), and the names bind nothing rather than a guess.
#[test]
fn a_loop_over_pairs_binds_nothing() {
    let (code, _) = one("struct Row { id: i32 }\n\
         fn count(rows: Vec[Row]) {\n\
         \x20   for (a, b) in rows { let n: i32 = a.idd }\n\
         }");
    assert_eq!(code, "NK1283");
}

/// A tuple pattern whose shape is not the value's is `NK1283` (#704): a
/// struct, a tuple of another width, a nested part that is no tuple. A pair
/// taken apart as a pair, and a value of unknown type, are not.
#[test]
fn a_tuple_pattern_of_another_shape_is_refused() {
    for source in [
        "struct Row { id: i32 }\nfn main() {\n    let (a, b) = Row { id: 1 }\n}",
        "fn main() {\n    let (a, b) = (1, 2, 3)\n}",
        "fn main() {\n    let x: i64 = 2\n    let (a, (b, c)) = (1, x)\n}",
        "struct Row { id: i32 }\nfn main() throws {\n    let rows = [Row { id: 1 }]\n    for (a, b) in rows { println(\"x\") }\n}",
        "fn main() throws {\n    let rows = [(1, 2, 3)]\n    for (a, b) in rows { println(f\"{a}{b}\") }\n}",
    ] {
        let (code, _) = one(source);
        assert_eq!(code, "NK1283", "{source}");
    }
    for source in [
        "fn main() throws {\n    let (a, b) = (1, 2)\n    println(f\"{a}{b}\")\n}",
        "fn main() throws {\n    let (a, (b, c)) = (1, (2, 3))\n    println(f\"{a}{b}{c}\")\n}",
        "fn main() throws {\n    let rows = [(1, 2)]\n    for (a, b) in rows { println(f\"{a}{b}\") }\n}",
    ] {
        assert!(
            !findings(source).iter().any(|f| f.code == "NK1283"),
            "{source}"
        );
    }
}

/// A parameter whose Rust type is a *bound* rather than a type is `?` in the
/// ledger, and this is why: `fs::write` accepts a `String`, a `&str` and a
/// buffer, so a claim of `&str` there would refuse a correct program.
#[test]
fn a_parameter_that_accepts_several_types_claims_none() {
    assert!(
        findings(
            "use std::fs\nuse std::io\n\nfn main() throws {\n\
         \x20   let text = io::read_to_string()\n\
         \x20   let path = \"out.txt\"\n\
         \x20   fs::write(path, fs::Root::Anywhere, text)\n\
         }"
        )
        .is_empty()
    );

    // …and the arity is still checked, which is the half that survives.
    let (code, _) =
        one("use std::fs\n\nfn main() throws { fs::write(\"out.txt\", fs::Root::Anywhere) }");
    assert_eq!(code, "NK1101");
}

/// Both directions of the rule at once: an unknown on either side fits.
///
/// **It is held still by an absence the language decides**, and it took two
/// goes to get there. The example was `cli::args().nth(1)`, which stopped being
/// unwritten the day that entry was written; the replacement was
/// `String::to_uppercase`, which lasted until somebody noticed it obviously has
/// a type and wrote *that* down. Every real `std` name is a candidate for being
/// written, so a test resting on one being absent is a test that breaks when the
/// ledger does its job.
///
/// **The source is [ADR-024](../../../docs/specification/adr/adr-024.md) D4's
/// erased generic**, which this comment already called the better one: an absence
/// the **language** decides rather than one the ledger happens to be silent
/// about. It became usable when a generic function started lowering with its
/// `<T>` ([ADR-295](../../../docs/specification/adr/adr-295.md)); before that it
/// did not compile at all.
///
/// It used to be `HashMap::keys`, whose signature said `(&HashMap[?, ?]) -> ?` —
/// and the question this comment pointed at *was* answered:
/// [ADR-105](../../../docs/specification/adr/adr-105.md) gave the ledger's type
/// language a word for a produced sequence, so `keys()` is a `Seq[$K] sync` and
/// handing one to an `i32` is the mismatch it always was. The fixture was meant
/// to be revisited with that answer, and this is that.
#[test]
fn a_value_from_a_signature_that_claims_nothing_fits_anywhere() {
    assert!(
        findings(
            "fn takes(a: i32) { }\n\
         fn hand[T](x: T) -> T { return x }\n\
         fn main() {\n\
         \x20   takes(hand(1))\n\
         }"
        )
        .is_empty()
    );
}

/// **And a signature that *is* written is checked**, which is the other half of
/// the same rule and what the example above stopped being able to show.
#[test]
fn a_value_from_a_written_signature_is_measured_against_the_parameter() {
    let (code, _) = one("use std::cli\n\nfn takes(a: i32) { }\n\
         fn main() { takes(cli::args().nth(1)) }");
    assert_eq!(code, "NK1102", "a `String?` is not an `i32`");
}

// --- the migration warning (ADR-309 D15) --------------------------------------

/// A string written before the `f` existed looks exactly like one that meant
/// its braces, so the change of meaning cannot be silent - Part III C.1 calls a
/// silent one a bug in this compiler.
#[test]
fn a_string_that_used_to_interpolate_is_warned_about() {
    let found = findings("fn main() throws { let name = \"welt\"\nprintln(\"hallo {name}\") }");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code, "NK1111");
    assert_eq!(found[0].severity, Severity::Warning);
    // Paste-ready, as Part III C.2 requires of every diagnostic.
    assert_eq!(
        found[0].help.as_deref(),
        Some("Write `f\"hallo {name}\"` if you want the value to appear.")
    );
}

/// **And it never fires on a program that is right.** This is the whole reason
/// it is a warning and not an error: a stylesheet, a regular expression and a
/// JSON document all hold braces, and `margin` is nobody's variable.
#[test]
fn braces_that_name_nothing_are_just_braces() {
    assert!(findings("fn main() throws { println(\"{ margin: 0 }\") }").is_empty());
    assert!(findings("fn main() throws { println(\"\\\\d{3}\") }").is_empty());
    assert!(findings("fn main() throws { println(\"{}\") }").is_empty());
    assert!(findings("fn main() throws { println(\"\\u{0041}\") }").is_empty());
}

/// The other half of the change of meaning: `"{{}}"` printed `{}` and now
/// prints itself.
#[test]
fn a_doubled_brace_in_a_plain_string_is_warned_about_too() {
    let found = findings("fn main() throws { print(\"{{}}\") }");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code, "NK1111");
    assert_eq!(found[0].severity, Severity::Warning);
    assert!(
        found[0].help.as_deref().unwrap().contains("write `\"{}\"`"),
        "{:?}",
        found[0].help
    );
}

/// An `f"…"` is held to nothing by this - it says what it is.
#[test]
fn an_f_string_is_never_warned_about() {
    assert!(findings("fn main() throws { let n = 1\nprintln(f\"{n}\") }").is_empty());
    assert!(findings("fn main() throws { let n = 1\nprintln(f\"{{{n}}}\") }").is_empty());
}

/// **The type comes from the syntax** (ADR-309 D2), so a `&str` return that
/// hands back an `f"…"` is the mistake it was before - and a plain string with
/// a brace in it is a `&str` rather than becoming a `String` by accident.
#[test]
fn the_type_of_a_literal_is_read_off_its_first_character() {
    let (code, _) = one("fn label(n: i32) -> ref String { return f\"{n} rows\" }");
    assert_eq!(code, "NK1104");
    assert!(findings("fn label() -> ref String { return \"{ a brace }\" }").is_empty());
}

// --- a written call that can fail (ADR-023 D8, ADR-loop-failure-v2 D1) -------------------

/// `NK2605`: the function calls something that can fail and declares nothing.
///
/// The same rule as `NK2701` one line earlier in the block, and the case the
/// rule was generalised *from*: ADR-loop-failure-v2 D1 says an implicit fallible call
/// "fails the enclosing function, exactly as a written call would" - and the
/// written call had no code. So a caller lowered in silence, and the ledger
/// then published `signature = "() -> String"` with no `throws` at all - a
/// committed file that other programs read (ADR-020) saying a function cannot
/// fail when its body provably can.
#[test]
fn a_written_call_that_can_fail_in_a_function_that_does_not_say_so_is_reported() {
    let (code, message) = one(
        "use std::fs\n\nfn liest() -> String throws { return fs::read_to_string(\"x.txt\", fs::Root::Anywhere) }\n\
         fn ruft() -> String { return liest() }",
    );
    assert_eq!(code, "NK2605");
    assert_eq!(message, "This function can fail, because `liest` can fail.");
}

/// The note is the contract, quoted from the ledger (Part III, C.4), and the
/// help names both of the language's ways out.
#[test]
fn the_note_quotes_the_callees_contract_and_the_help_is_a_way_out() {
    let found = findings(
        "enum ConfigError { NotFound }\n\
         impl Error for ConfigError { fn message(ref self) -> String { return \"nf\" } }\n\
         fn liest() -> String throws { throw ConfigError::NotFound }\n\
         fn ruft() -> String { return liest() }",
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0]
            .notes
            .iter()
            .any(|n| n.contains("`liest` can fail with `ConfigError`")),
        "{:#?}",
        found[0].notes
    );
    let help = found[0].help.as_deref().unwrap_or_default();
    assert!(help.contains("Add `throws` to `ruft`"), "{help}");
    assert!(help.contains("catch"), "{help}");
}

/// …and nothing at all once the function says so, or catches it.
///
/// Both of these are correct programs, and the one thing this checker may
/// never do is refuse one.
#[test]
fn a_declared_throws_or_a_catch_is_the_end_of_it() {
    let declared = "use std::fs\n\nfn liest() -> String throws { return fs::read_to_string(\"x.txt\", fs::Root::Anywhere) }\n\
                    fn ruft() -> String throws { return liest() }";
    assert!(findings(declared).is_empty(), "{:#?}", findings(declared));

    let caught = "use std::fs\n\nfn liest() -> String throws { return fs::read_to_string(\"x.txt\", fs::Root::Anywhere) }\n\
                  fn ruft() -> String { return liest() catch { return \"\" } }";
    assert!(findings(caught).is_empty(), "{:#?}", findings(caught));
}

/// A `catch` covers what it guards and not what its **handler** does.
///
/// `contracts::order` reached the same conclusion about the same shape: the
/// handler is ordinary code, and a failure raised inside one leaves the
/// function like any other. Reading the handler as covered would be the
/// fail-open direction ADR-010 D1 forbids.
#[test]
fn a_catch_handler_is_not_itself_caught() {
    let (code, _) = one(
        "use std::fs\n\nfn liest() -> String throws { return fs::read_to_string(\"x.txt\", fs::Root::Anywhere) }\n\
         fn ruft() -> String { return liest() catch { return liest() } }",
    );
    assert_eq!(code, "NK2605");
}

/// A method call is a written call too, and the receiver's type is what makes
/// it answerable (ADR-288).
#[test]
fn a_method_that_can_fail_is_the_same_rule() {
    let (code, message) = one("enum ZuVoll { Voll }\n\
         impl Error for ZuVoll { fn message(ref self) -> String { return \"voll\" } }\n\
         struct Stats { n: i64 }\n\
         impl Stats {\n\
             fn add(ref self, v: i64) throws { if self.n > 100 { throw ZuVoll::Voll } }\n\
         }\n\
         fn record(s: Stats) { s.add(1) }");
    assert_eq!(code, "NK2605");
    assert_eq!(
        message,
        "This function can fail, because `Stats::add` can fail."
    );
}

/// ...and it still refuses now that the `?` is emitted for it.
///
/// The two halves have to stay the two halves: the emitter writes the `?` only
/// where the function declares `throws`, and this is what guarantees the `?`
/// always has somewhere to go. An inference that gave `record` a `throws` it
/// never wrote would have made the lowering work and the ledger lie (ADR-023
/// D1, ADR-loop-failure-v2 D1), so the refusal is load-bearing rather than a leftover.
#[test]
fn the_refusal_does_not_weaken_when_the_method_call_propagates() {
    let body = "enum ZuVoll { Voll }\n\
         impl Error for ZuVoll { fn message(ref self) -> String { return \"voll\" } }\n\
                struct Stats { n: i64 }\n\
                impl Stats {\n\
                    fn add(ref self, v: i64) -> i64 throws {\n\
                        if self.n + v > 100 { throw ZuVoll::Voll }\n\
                        return self.n + v\n\
                    }\n\
                }\n";

    // Undeclared: refused, and the set the emitter reads is not what decides it.
    let (code, _) = one(&format!(
        "{body}fn record(s: Stats) -> i64 {{ return s.add(1) }}"
    ));
    assert_eq!(code, "NK2605");

    // Declared: nothing to say, and this is the program that lowers with a `?`.
    let declared = format!("{body}fn record(s: Stats) -> i64 throws {{ return s.add(1) }}");
    assert!(findings(&declared).is_empty(), "{:#?}", findings(&declared));

    // Caught at the call: nothing to say either, and no `?` is emitted there.
    let caught =
        format!("{body}fn record(s: Stats) -> i64 {{ return s.add(1) catch {{ return 0 }} }}");
    assert!(findings(&caught).is_empty(), "{:#?}", findings(&caught));
}

/// What the emitter is handed, said of the checker's own output.
///
/// ADR-288: there is one type checker, and the emitter is not a second one. So
/// the answer about which method calls can fail is computed here, keyed by the
/// statement it is in and the method's name, and the emitter looks it up. Two
/// calls of the same name in one statement where only one can fail produce no
/// entry at all - the set never claims a call fails that does not.
#[test]
fn the_checker_says_which_method_calls_can_fail() {
    let source = "enum ZuVoll { Voll }\n\
         impl Error for ZuVoll { fn message(ref self) -> String { return \"voll\" } }\n\
                  struct A { n: i64 }\n\
                  impl A {\n\
                      fn add(ref self, v: i64) -> i64 throws {\n\
                          if self.n > 100 { throw ZuVoll::Voll }\n\
                          return self.n + v\n\
                      }\n\
                  }\n\
                  struct B { n: i64 }\n\
                  impl B {\n\
                      fn add(ref self, v: i64) -> i64 { return self.n + v }\n\
                      fn plain(ref self) -> i64 { return self.n }\n\
                  }\n\
                  fn one_of_them(a: A) -> i64 throws { return a.add(1) }\n\
                  fn neither(b: B) -> i64 { return b.plain() }\n\
                  fn both_names(a: A, b: B) -> i64 throws { return a.add(1) + b.add(2) }";
    let parsed = parse_to_ast(source).expect("the source parses");
    let fallible = nikaia::testing::check::propagation_against(
        &parsed,
        &[],
        &nikaia::contracts::infer(&parsed),
        // No described crates.
        &nikaia::ledger_columns::ledger_empty(),
        // No allowlist: a build given none reads nothing (ADR-310 D4).
        &nikaia::testing::assets::Reads::none(),
    )
    .fallible_methods;

    // Keyed by the receiver's node (ADR-340 D5, #558): `a.add(1)` in
    // `one_of_them` and `a.add(1)` in `both_names` fail, `b.add(2)` beside it
    // and `b.plain()` do not, so the pair in `both_names` is no longer one
    // answer for two calls.
    assert_eq!(
        fallible.len(),
        2,
        "only the two calls on `a` belong in the set: {fallible:?}"
    );
}

/// **A call through a head nothing declares is `NK1181`**, as a value through
/// one is ([ADR-286](../../../docs/specification/adr/adr-286.md) D31, #488).
///
/// This used to be silence, read as C.4's: but C.4 is about **types** the
/// checker cannot see, and whether a head exists is always known. Silence
/// sent the call to `rustc`, which said *cannot find module or crate* about a
/// file nobody wrote.
#[test]
fn a_call_through_a_head_nothing_declares_is_refused() {
    let found = findings("fn ruft() -> i64 { return fremd::macht_irgendwas(1) }");
    assert!(found.len() == 1 && found[0].code == "NK1181", "{found:#?}");
}

// --- the withdrawn automatic argument names (Part I 5.3) ---------------------

/// **A lambda that reaches for `a` is refused, and the message says what
/// happened to the form** ([ADR-277](../../../docs/specification/adr/adr-277.md)
/// D1).
///
/// These tests used to hold the opposite: `NK1114`, a warning, because named
/// arguments were the normal form and the automatic naming was carried as
/// experimental. It is withdrawn now - and the reason the refusal has to be
/// *this* compiler's is Part III C.1: `xs.map fn { a + 1 }` lowers to
/// `|| { a + 1 }`, and `rustc` would say *cannot find value `a`* about a file
/// nobody wrote.
#[test]
fn a_lambda_that_reaches_for_a_withdrawn_name_is_refused() {
    for source in [
        "fn ids(xs: Vec[i64]) -> Vec[i64] { return xs.map fn { a + 1 } }",
        "fn total(xs: Vec[i64]) -> Vec[i64] { return xs.map fn { a + b } }",
    ] {
        // The lambda names no argument where `map` hands it one: `NK1101`
        // beside it (Part I 5.3, #703).
        let found: Vec<_> = findings(source)
            .into_iter()
            .filter(|f| f.code != "NK1101")
            .collect();
        assert!(!found.is_empty(), "{source}");
        assert!(
            found.iter().all(|f| f.code == "NK1117"),
            "{source}: {found:#?}"
        );
        assert!(
            found.iter().all(|f| f.severity == Severity::Error),
            "{source}: refused, not warned about"
        );
        let notes = found[0].notes.join(" ");
        assert!(notes.contains("no longer there automatically"), "{notes}");
        let help = found[0].help.as_deref().unwrap_or_default();
        assert!(help.contains("fn ("), "{help}");
    }
}

/// **Outside a lambda, `a` is just a name nothing declares**: the note about
/// withdrawn lambda arguments would explain a mistake nobody made.
#[test]
fn a_stray_a_outside_a_lambda_gets_the_general_note() {
    let found = findings("fn main() {\n    a\n}\n");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code, "NK1117");
    let notes = found[0].notes.join(" ");
    assert!(!notes.contains("no longer there automatically"), "{notes}");
}

/// **A lambda that names its arguments is fine**, and so is one that names
/// `_` and reaches for nothing it did not declare. A lambda that names none
/// takes none (Part I 5.3), so `map`'s is written `fn(_) { 7 }` (#703).
#[test]
fn a_lambda_that_declares_what_it_uses_is_not_refused() {
    for source in [
        "fn ids(xs: Vec[i64]) -> Vec[i64] { return xs.map fn(x) { x + 1 } }",
        // The three letters are ordinary names once they are declared.
        "fn ids(xs: Vec[i64]) -> Vec[i64] { return xs.map fn(a) { a + 1 } }",
        "fn sevens(xs: Vec[i64]) -> Vec[i64] { return xs.map fn(_) { 7 } }",
        "fn shout(xs: Vec[i64]) -> Vec[i64] { return xs.map fn(_) { let n = 1\n n } }",
        // A local called `a` is a local now, which is the whole of what the
        // withdrawal bought.
        "fn ids(xs: Vec[i64]) -> Vec[i64] { return xs.map fn(_) { let a = 1\n a } }",
    ] {
        assert!(
            findings(source).is_empty(),
            "{source}: {:#?}",
            findings(source)
        );
    }
}

// --- a view of a generic type, and of a transparent one (Part I 6.5) ---------

/// **A view of a generic type keeps its type.** It used to answer nothing, which
/// left every `&Vec[…]`, `&HashMap[…]` and `&Shared[…]` unchecked - so a
/// mismatch was reported by `rustc`, about the generated file, which is the one
/// thing Part III C.1 forbids.
#[test]
fn a_view_of_a_generic_type_is_checked_by_this_compiler() {
    let (code, message) = one("fn count(text: ref String) -> i64 { return 1 }\n\
         fn probe(xs: Vec[i64]) -> i64 { return count(ref xs) }");
    assert_eq!(code, "NK1102");
    assert!(message.contains("a view of a `Vec[i64]`"), "{message}");
}

/// And the matching case is accepted, so the rule above is a rule and not a
/// blanket refusal.
#[test]
fn a_view_of_a_generic_type_fits_the_same_view() {
    assert!(
        findings(
            "fn total(xs: ref Vec[i64]) -> i64 { return 1 }\n\
             fn probe(xs: Vec[i64]) -> i64 { return total(xs) }"
        )
        .is_empty(),
        "a view of the declared type must fit"
    );
}

/// **A transparent container is seen through.** Part III says `fs::Mapped`
/// derefs to `Bytes`, and `std`'s ledger spells it: `fs::Mapped::deref` is
/// `(ref Mapped) -> ref(self) Bytes`. Nothing consulted that entry once, so a
/// function taking a view refused a mapped file.
#[test]
fn a_view_of_a_transparent_container_fits_what_it_derefs_to() {
    assert!(
        findings(
            "use std::fs\n\nfn count(b: ref Bytes) -> i64 { return 1 }\n\
             fn probe() -> i64 throws { let m = fs::map(\"x\", fs::Root::Anywhere)\n return count(m) }"
        )
        .is_empty(),
        "a mapped file must fit a view of bytes"
    );
}

/// Seeing through one is a **rescue** and never a rule of its own: a container
/// whose `deref` gives something else is still refused, with this compiler's own
/// words.
#[test]
fn a_transparent_container_does_not_fit_just_anything() {
    let (code, message) = one(
        "use std::fs\n\nfn count(n: ref Vec[i64]) -> i64 { return 1 }\n\
         fn probe() -> i64 throws { let m = fs::map(\"x\", fs::Root::Anywhere)\n return count(ref m) }",
    );
    assert_eq!(code, "NK1102");
    assert!(message.contains("a view of a `fs::Mapped`"), "{message}");
}

/// A view of a view is the view. `&&str` is not a type this language has.
#[test]
fn a_view_of_a_view_is_the_view() {
    assert!(
        findings(
            "fn count(text: ref String) -> i64 { return 1 }\n\
             fn probe(text: ref String) -> i64 { return count(text) }"
        )
        .is_empty(),
        "a view of a view must still fit"
    );
}

// --- a shared value: where one is made, and where it is refused (Part I 6.2) --

/// **A call on the type makes the first handle**, and it is the only thing that
/// does ([ADR-281](../../../docs/specification/adr/adr-281.md) D2).
///
/// The annotation used to be the constructor
/// ([ADR-312](../../../docs/specification/adr/adr-312.md)), which meant the
/// places a hull could be made were a **list** - and a list somebody keeps
/// complete is a list with holes in it.
#[test]
fn a_call_on_the_type_makes_a_plain_value_shared() {
    assert!(
        findings(
            "struct Conn { host: String }\n\
             fn connect() -> Conn { return Conn { host: \"h\" } }\n\
             fn main() { let db = Shared(connect()) }"
        )
        .is_empty(),
        "the call is where the sharing starts"
    );
}

/// …and it stands wherever an expression may, a struct literal's field included.
///
/// **That is the whole of what changed**
/// ([ADR-281](../../../docs/specification/adr/adr-281.md) D2). There used to be
/// two positions where a plain value could become a shared one, and they were a
/// list somebody had to keep complete. A call needs no list.
#[test]
fn the_constructor_stands_where_any_expression_may() {
    assert!(
        findings(
            "struct Conn { host: String }\n\
             struct Pool { db: Shared[Conn] }\n\
             fn connect() -> Conn { return Conn { host: \"h\" } }\n\
             fn main() { let p = Pool { db: Shared(connect()) } }"
        )
        .is_empty(),
        "a field takes one like anywhere else"
    );
}

/// **A call site is not such a place** (`NK1115`).
///
/// A call in which the word does not appear would move the cleanup point
/// silently, and at such a place there would be no saying whether the value was
/// handed on or duplicated. So it is refused, and the message points at the line
/// where the sharing belongs.
#[test]
fn a_call_that_wants_a_shared_value_and_is_given_a_plain_one_is_refused() {
    let (code, message) = one("struct Conn { host: String }\n\
         fn keep(db: Shared[Conn]) { }\n\
         fn connect() -> Conn { return Conn { host: \"h\" } }\n\
         fn main() { let db = connect()\n keep(db) }");
    assert_eq!(code, "NK1115");
    assert_eq!(message, "`keep` takes a shared value, but `db` isn't one.");
    let help = findings(
        "struct Conn { host: String }\n\
         fn keep(db: Shared[Conn]) { }\n\
         fn connect() -> Conn { return Conn { host: \"h\" } }\n\
         fn main() { let db = connect()\n keep(db) }",
    )[0]
    .help
    .clone()
    .expect("Part III C.2: every diagnostic names a way out");
    assert!(
        help.contains("Shared(db)"),
        "the way out is the constructor, at the call (ADR-281 D2): {help}"
    );
}

/// A shared value handed where a shared value is wanted is fine, and nothing
/// about the rule above reaches it.
#[test]
fn a_shared_value_fits_a_shared_parameter() {
    assert!(
        findings(
            "struct Conn { host: String }\n\
             fn keep(db: Shared[Conn]) { }\n\
             fn connect() -> Conn { return Conn { host: \"h\" } }\n\
             fn main() { let db = Shared(connect())\n keep(db) }"
        )
        .is_empty(),
        "a handle fits a parameter that takes one"
    );
}

/// **Lending the inner value out duplicates nothing, and the checker is what
/// makes it writable.** `serve(&db)` takes a view of the value inside, through
/// `Shared::deref` and [ADR-042](../../../docs/specification/adr/adr-042.md) D2 -
/// a generic container seen through with what *this* one holds (ADR-288).
#[test]
fn a_view_of_a_shared_value_is_a_view_of_what_it_holds() {
    assert!(
        findings(
            "struct Conn { host: String }\n\
             fn serve(db: ref Conn) { }\n\
             fn connect() -> Conn { return Conn { host: \"h\" } }\n\
             fn main() { let db = Shared(connect())\n serve(db) }"
        )
        .is_empty(),
        "a function that only uses the value takes an ordinary view"
    );
}

/// Seeing a `Shared` through is still a **rescue**: one that holds something
/// else is refused, with this compiler's own words rather than rustc's.
#[test]
fn a_shared_value_does_not_fit_a_view_of_just_anything() {
    let (code, message) = one("struct Conn { host: String }\n\
         fn count(n: ref Vec[i64]) { }\n\
         fn connect() -> Conn { return Conn { host: \"h\" } }\n\
         fn main() { let db = Shared(connect())\n count(ref db) }");
    assert_eq!(code, "NK1102");
    assert!(message.contains("a view of a `Shared[Conn]`"), "{message}");
}

// --- a literal that does not fit its type (Part I 2.2) -----------------------

/// `NK1116` at each of the three places a type stands beside a literal.
///
/// ADR-285 D29. This was already refused where it was written - but by `rustc`,
/// in Rust's words, down to the lint name `overflowing_literals` and the advice
/// to use a `u32`, about a file nobody wrote. So the point is not to prevent an
/// abort, which never happened: it is to take the message back (Part III, C.1).
#[test]
fn a_literal_too_large_for_its_type_is_refused_by_this_compiler() {
    for source in [
        // An annotated `let`.
        "fn main() { let x: i32 = 3000000000 }",
        // A `return` against a declared result.
        "fn gives() -> i32 { return 5000000000 }",
        // An argument whose parameter says what it takes. Asked after the callee
        // is resolved, because a free call walks its arguments before it knows
        // what they are measured against.
        "fn takes(n: i32) -> i32 { return n }\nfn main() { takes(4000000000) }",
    ] {
        let found = findings(source);
        let it = found
            .iter()
            .find(|f| f.code == "NK1116")
            .unwrap_or_else(|| panic!("no NK1116 for {source}: {found:#?}"));
        assert!(it.message.contains("doesn't fit in an `i32`"), "{it:#?}");
        assert!(
            it.notes.iter().any(|n| n.contains("-2147483648")),
            "the range belongs in the note: {it:#?}"
        );
        assert!(
            it.help.as_deref().is_some_and(|h| h.contains("i64")),
            "every error names a way out (Part III C.2): {it:#?}"
        );
    }
}

/// And a literal that fits is not mentioned, including at the edges.
#[test]
fn a_literal_that_fits_is_not_mentioned() {
    for source in [
        "fn main() { let x: i32 = 2147483647 }",
        "fn main() { let x: i64 = 5000000000 }",
        // No type beside it: a bare literal fits every numeric type, which is
        // what makes `add(3)` right wherever the parameter is numeric.
        "fn main() { let x = 3000000000 }",
    ] {
        assert!(
            !findings(source).iter().any(|f| f.code == "NK1116"),
            "{source} must not be refused"
        );
    }
}

/// **A name pins the type its own value took**
/// ([ADR-285](../../../docs/specification/adr/adr-285.md) D26), so a constant
/// reached through one is arithmetic in that type.
///
/// `let a = 2000000000` is an `i32` — the first type that holds it — so `a + a`
/// is an `i32` sum and does not fit. That is the same answer Kotlin and Rust
/// give, and the way out is one word: `let a: i64 = …`. What changes is who
/// says so: this was `rustc`'s *"this arithmetic operation will overflow"*
/// about the generated file (Part III, C.1).
///
/// **It is deliberately not widened.** Widening `a + a` would mean widening
/// `a`'s declaration, which is a walk back from a use to a binding — the one
/// analysis ADR-285 was cheap for not needing.
#[test]
fn a_constant_reached_through_a_name_is_arithmetic_in_that_name_s_type() {
    let found = findings("fn main() { let a = 2000000000\n let c = a + a }");
    let it = found
        .iter()
        .find(|f| f.code == "NK1116")
        .unwrap_or_else(|| panic!("no NK1116: {found:#?}"));
    assert!(it.message.contains("comes to 4000000000"), "{it:#?}");
    assert!(it.message.contains("doesn't fit in an `i32`"), "{it:#?}");

    // And the way out compiles, because the declaration pins the wider type.
    assert!(
        !findings("fn main() { let a: i64 = 2000000000\n let c = a + a }")
            .iter()
            .any(|f| f.code == "NK1116"),
        "the annotated form is a correct program"
    );
}

/// **A constant no type holds is refused here too**, which is what makes the
/// rule total: every constant integer expression gets an answer from this
/// compiler. It takes the first type that holds it, and where none does, the
/// message is ours and names the wider one it fell out of.
#[test]
fn a_constant_that_no_type_holds_is_refused_in_this_language_s_words() {
    let found = findings("fn main() { let huge = 9000000000000000000 + 9000000000000000000 }");
    let it = found
        .iter()
        .find(|f| f.code == "NK1116")
        .unwrap_or_else(|| panic!("no NK1116: {found:#?}"));
    assert!(it.message.contains("doesn't fit in an `i64`"), "{it:#?}");
    // A value an `i64` does not hold and a `u64` does is pointed at the
    // `u64` (ADR-285 D19); one past both is told the widest there is.
    assert!(
        it.help.as_deref().is_some_and(|h| h.contains("`u64`")),
        "every error names a way out (Part III C.2): {it:#?}"
    );
    let past = findings("fn main() { let huge = 18000000000000000000 + 18000000000000000000 }");
    assert!(
        past.iter()
            .any(|f| f.code == "NK1116" && f.help.as_deref().is_some_and(|h| h.contains("widest"))),
        "{past:#?}"
    );
    // **A fold past the 65 bits has no number to name**
    // ([ADR-294](../../../docs/specification/adr/adr-294.md) D11), and says what
    // it is past.
    assert!(
        past.iter()
            .any(|f| f.code == "NK1116" && f.message.contains("more than 18446744073709551615")),
        "{past:#?}"
    );
}

/// **An operation a declared operand pins, past the 65 bits** - in an `f"…"`
/// hole, where no `let` stands beside it (issue #176) - is said as what it is
/// past, heading the way its sign goes: the checker counts in
/// `integers.nika`'s magnitude and sign, and a step that leaves them has no
/// number to name ([ADR-294](../../../docs/specification/adr/adr-294.md) D11).
#[test]
fn an_operation_past_every_type_is_said_with_its_sign() {
    let up = findings(
        "fn main() throws {\n    let a: u64 = 18446744073709551615\n    println(f\"{a * 2}\")\n}\n",
    );
    assert!(
        up.iter()
            .any(|f| f.code == "NK1116" && f.message.contains("more than 18446744073709551615")),
        "{up:#?}"
    );
    let down = findings(
        "fn main() throws {\n    let a: i64 = -9223372036854775807\n    println(f\"{a * 9223372036854775807}\")\n}\n",
    );
    assert!(
        down.iter()
            .any(|f| f.code == "NK1116" && f.message.contains("less than -18446744073709551615")),
        "{down:#?}"
    );
}

/// **A declared operand holds every step to its type**
/// ([ADR-294](../../../docs/specification/adr/adr-294.md) D11, the refinement):
/// `a + a - a` ends inside an `i32`, and its first step does not - which the
/// language below refuses, so this does, with the step's number.
///
/// A bare `let a = 2000000000` is an open number (ADR-285 D25), which pins
/// nothing until its uses decide: its step is measured with the type they
/// decide, `i32` where nothing asks for more (0.0.280).
#[test]
fn a_step_that_leaves_the_pinned_type_is_refused_where_it_leaves() {
    let found = findings("fn main() { let a: i32 = 2000000000\n let c = a + a - a }");
    let it = found
        .iter()
        .find(|f| f.code == "NK1116")
        .unwrap_or_else(|| panic!("no NK1116: {found:#?}"));
    assert!(it.message.contains("comes to 4000000000"), "{it:#?}");
    assert!(it.message.contains("`i32`"), "{it:#?}");

    // The wider declaration holds every step.
    assert!(
        !findings("fn main() { let a: i64 = 2000000000\n let c = a + a - a }")
            .iter()
            .any(|f| f.code == "NK1116"),
        "the annotated form is a correct program"
    );
    // **An open number's step** is held to what the number became.
    assert!(
        findings("fn main() { let a = 2000000000\n let c = a + a - a }")
            .iter()
            .any(|f| f.code == "NK1116" && f.message.contains("4000000000")),
        "an open number's step past its type"
    );
    assert!(
        !findings("fn main() { let a = 2000000000\n let c = a + a - a\n let w: i64 = a }")
            .iter()
            .any(|f| f.code == "NK1116"),
        "a use that makes it an `i64` holds the step"
    );
    // And a fold with nothing pinned is judged by what it comes to.
    assert!(
        !findings("fn main() { let c = 2000000000 + 2000000000 - 2000000000 }")
            .iter()
            .any(|f| f.code == "NK1116"),
        "a literal pins nothing"
    );
}

/// **And it reaches a name inside an expression**, which is what
/// issue #266 carried: `NK1117` used to fire only where a
/// statement *was* one name, so `let n = q + 1` was passed over in silence and
/// `rustc` refused the generated file about a name the user did write.
///
/// The list of what declares a name had to be complete first, and it was not.
/// Two sources were missing, and the corpus is what found them:
///
/// * a **template's `<for>`** — `<for r in :rows>{r.name}</for>` declares `r`
///   for the holes inside it (ADR-017), which `examples/escaping/src/main.nika` writes;
/// * a **config option** — `fn f(a: i64; separator: &str = " ")` (Part I 5.1)
///   was simply absent from the checker's scope frame, which nothing noticed
///   while a name in an expression was never asked about.
#[test]
fn an_undeclared_name_inside_an_expression_is_refused_too() {
    for (source, name) in [
        ("fn main() { let n = q + 1 }", "q"),
        // The misparse the statement rule was built for, one position over. It
        // used to be `1_000`, which was a number beside a name; since
        // [ADR-285](../../../docs/specification/adr/adr-285.md) that is the
        // number `1000`, and what is left of the reading is the leading
        // underscore, which is a name in every language that has both.
        ("fn main() { let n = _000 + 1 }", "_000"),
        // A name followed by a block, which used to be `quote { … }` here: that
        // parsed as `let q = quote` beside a block and lowered in silence, and
        // this is the row of `docs/spec-promises.md` it answered. `quote` is a
        // **reserved word** since
        // [ADR-304](../../../docs/specification/adr/adr-304.md), so it no
        // longer reaches this check at all - the grammar refuses it first, which
        // is the earlier and better place. The shape is what mattered, so an
        // ordinary name stands here now.
        ("fn main() { let q = builder\n{ 1 + 1 } }", "builder"),
        // Inside an interpolation, which is Nikaia source too (ADR-309 D13).
        (r#"fn main() { let s = f"{nope}" }"#, "nope"),
        // And as an argument.
        (
            "fn f(n: i64) -> i64 { return n }
fn main() { f(gone) }",
            "gone",
        ),
    ] {
        let found = findings(source);
        let it = found
            .iter()
            .find(|f| f.code == "NK1117")
            .unwrap_or_else(|| panic!("no NK1117 for {source}: {found:#?}"));
        assert!(
            it.message
                .contains(&*format!("`{name}` isn't declared anywhere")),
            "{it:#?}"
        );
        assert_eq!(
            found.iter().filter(|f| f.code == "NK1117").count(),
            1,
            "one mistake, one finding: {found:#?}"
        );
    }
}

/// **And the two sources the corpus found are declarations like any other.**
#[test]
fn a_template_binding_and_a_config_option_declare_a_name() {
    for source in [
        // A template's `<for>`, which is `examples/escaping/src/main.nika`'s shape.
        r#"
use html

struct Row { name: String }
fn table(rows: Vec[Row]) -> String {
    return dsl html {
        <for r in :rows><td>{r.name}</td></for>
    } eod
}
"#,
        // A config option, which is `examples/tally/src/main.nika`'s.
        r#"
fn summary(lines: i64; separator: ref String = " ") -> String {
    return f"{lines}{separator}"
}
"#,
    ] {
        let found = findings(source);
        assert!(
            !found.iter().any(|f| f.code == "NK1117"),
            "{source} declares every name it uses: {found:#?}"
        );
    }
}

// --- a sum of constants that cannot fit (ADR-285) ------------------------

/// **The gap [ADR-285](../../../docs/specification/adr/adr-285.md) named, closing.**
/// `let b = a + 1` where `a` is a constant `i32` at its ceiling was refused by
/// `rustc` with *"attempt to compute `i32::MAX + 1_i32`, which would overflow"* -
/// about the generated file, which is the Part III C.1 class.
///
/// What makes the bare `let` answerable is that an operand's **declaration**
/// pins the type: a literal alone still has none, which is the case below that
/// must stay accepted.
#[test]
fn a_sum_of_constants_that_cannot_fit_is_refused_here() {
    for (source, comes_to) in [
        // The record's own example: the type comes from `a`, not from the `let`.
        (
            "fn main() { let a: i32 = 2147483647\nlet b = a + 1 }",
            "2147483648",
        ),
        // A product, and through two bindings.
        (
            "fn main() { let a: i32 = 2000000000\nlet b = a\nlet c = b * 2 }",
            "4000000000",
        ),
        // Negation past the floor, which has no matching positive (ADR-285 D7).
        (
            "fn main() { let a: i32 = 2147483647\nlet b = -a - 2 }",
            "-2147483649",
        ),
        // An annotation rather than an operand pins it, and the sum is folded
        // all the same.
        ("fn main() { let x: i32 = 2147483000 + 1000 }", "2147484000"),
        // And an `i64` has a ceiling too: the fold is in an `i128` so that the
        // number it reports is the one the program wrote rather than a wrapped
        // one.
        (
            "fn main() { let a: i64 = 9223372036854775807\nlet b = a + 1 }",
            "9223372036854775808",
        ),
    ] {
        let found = findings(source);
        let it = found
            .iter()
            .find(|f| f.code == "NK1116")
            .unwrap_or_else(|| panic!("no NK1116 for {source}: {found:#?}"));
        assert!(
            it.message.contains(comes_to),
            "the message says what it comes to, because that is the part the \
             reader cannot see: {it:#?}"
        );
    }
}

/// **And the polarity holds** (Part III, C.4): everything this checker cannot
/// evaluate is accepted.
///
/// All but one of these `rustc` accepts as well, so this compiler and the one
/// below agree. **The exception is the unpinned literal**, and it is the
/// issue #142 out-of-range-literal case rather than a new one: `rustc` refuses
/// `3000000000 + 1` because it *has* inference and defaults the literal to an
/// `i32`, and this checker has none - so refusing here would also refuse the
/// program that passes the sum to an `i64`, which is the one thing it may never
/// do. The residue stays one entry rather than becoming two.
#[test]
fn a_sum_this_checker_cannot_evaluate_is_not_refused() {
    for source in [
        // The pinned type is wide enough.
        "fn main() { let a: i64 = 2147483647\nlet b = a + 1 }",
        // Nothing pins a type at all: `3000000000 + 1` is an `i64` wherever a
        // use asks for one (Part I 2.4) - the §1.5 residue.
        "fn main() { let b = 3000000000 + 1 }",
        // A `mut` local may have been given another value before the name is
        // read again, and this checker does not follow assignments.
        "fn main() { let mut c: i32 = 2147483647\nc = 1\nlet d = c + 1 }",
        // A cast is not folded, and this is the way a program says it meant the
        // wider type.
        "fn main() { let e: i32 = 2147483647\nlet g = e as i64 + 1 }",
        // A parameter is not a constant.
        "fn add(n: i32) -> i32 { return n + 1 }",
        // Neither is a `for` binding.
        "fn main() { for i in 0..=3 { let h = i + 1 } }",
    ] {
        let found = findings(source);
        assert!(
            !found.iter().any(|f| f.code == "NK1116"),
            "{source} must not be refused: {found:#?}"
        );
    }
}

// --- a division by a constant zero (`NK1118`) -------------------------------

/// ADR-285 D29.5. The same mechanism found the same class one operator over:
/// `rustc`'s `unconditional_panic`, saying *"attempt to divide `1_i32` by
/// zero"* about the generated file.
#[test]
fn a_division_by_a_constant_zero_is_refused_here() {
    for (source, says) in [
        ("fn main() { let q = 10 / 0 }", "divides by zero"),
        (
            "fn main() { let r = 10 % 0 }",
            "takes the remainder by zero",
        ),
        // Through a binding, which is the shape a program actually reaches it by.
        (
            "fn main() { let n: i32 = 0\nlet q = 1 / n }",
            "divides by zero",
        ),
    ] {
        let found = findings(source);
        let it = found
            .iter()
            .find(|f| f.code == "NK1118")
            .unwrap_or_else(|| panic!("no NK1118 for {source}: {found:#?}"));
        assert!(it.message.contains(says), "{it:#?}");
    }
}

/// A divisor this checker cannot prove is zero says nothing: that division
/// aborts at run time, naming the Nikaia line (ADR-300).
#[test]
fn a_divisor_that_is_not_a_proven_zero_is_not_mentioned() {
    for source in [
        "fn main() { let n: i32 = 2\nlet q = 10 / n }",
        "fn half(n: i32) -> i32 { return n / 2 }",
        "fn by(n: i32, d: i32) -> i32 { return n / d }",
    ] {
        let found = findings(source);
        assert!(
            !found.iter().any(|f| f.code == "NK1118"),
            "{source} must not be refused: {found:#?}"
        );
    }
}

// --- a word this language does not know (`NK1117`) ---------------------------

/// **A statement that is one undeclared name is refused here**, not by `rustc`.
///
/// The grammar is scannerless, so a word this language has no rule for is read as
/// a name - and a name in statement position is a legal statement. Measured, each
/// of these lowered without a word and was then refused by `rustc` about a file
/// nobody wrote (Part III, C.1):
///
/// * `assert c` - a keyword this language does not have;
/// * `unsafe { … }` - the same, with a block after it;
/// * `let n = 1_000` - which *was* `1` beside the name `_000`, and is the
///   number `1000` since [ADR-285](../../../docs/specification/adr/adr-285.md).
///   It stands here as `_000` alone, which is the part of that reading the
///   language kept: a **leading** underscore is a name.
#[test]
fn a_word_this_language_does_not_know_is_refused() {
    // **`unsafe` used to be one of these and is a construct now**
    // ([ADR-c-boundary-v2](../../../docs/specification/adr/adr-c-boundary-v2.md) D1): the word
    // joined Part I 2.1's list the way that list says one does, with its rule
    // in the same change. It is here as the shape it left, because a word
    // moving *onto* the list is the direction that breaks programs and the one
    // worth a line.
    assert!(
        parse_to_ast("fn main() throws {\n    unsafe { println(\"x\") }\n}").is_ok(),
        "`unsafe` and a block is a construct now, not a name nothing declares"
    );
    let (code, message) = one("fn main() throws {\n    println(f\"{_000}\")\n}");
    assert_eq!(code, "NK1117");
    assert!(message.contains("_000"), "{message}");
    // **`assert` left this list with its construct**
    // ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D1): it is a
    // function now, and the statement form Part III 14.1 used to write is the
    // name alone - which is told how the call is written.
    let (code, message) = one("fn main() {\n    let c = true\n    assert\nc\n}");
    assert_eq!(code, "NK1195");
    assert!(message.contains("assert(cond)"), "{message}");
}

/// And the names that **are** declared are not refused - the half that decides
/// whether the rule above is usable.
///
/// A block's value is the shape most at risk: `fn f() -> i64 { x }` is a
/// statement that is one name, and it is how a function hands something back.
#[test]
fn a_name_something_declares_is_not_refused() {
    for source in [
        // a local, as a block's value
        "fn f() -> i64 {\n    let x = 7\n    x\n}",
        // a parameter
        "fn f(n: i64) -> i64 {\n    n\n}",
        // a function of this program, named rather than called
        "fn helper() -> i64 {\n    return 1\n}\n\nfn f() {\n    helper\n}",
        // `error`, which a `catch` block binds
        "use std::fs\n\nfn f(p: ref String) throws {\n    fs::read_to_string(p, fs::Root::Anywhere) catch { println(f\"{error}\") }\n}",
    ] {
        assert!(
            findings(source).is_empty(),
            "{source}\n{:#?}",
            findings(source)
        );
    }
}

/// **A struct or an enum named as a value is `NK1230`** (Part II 10.3, #704):
/// the name is declared, so it is not `NK1117`, but without a constructor it
/// stands for no value. One with a constructor is that constructor (`NK1149`).
#[test]
fn a_type_named_as_a_value_is_refused() {
    for source in [
        "struct Conn { id: i64 }\n\nfn f() {\n    Conn\n}",
        "struct Conn { id: i64 }\n\nfn main() {\n    let c = Conn\n}",
        "struct Conn { id: i64 }\nfn take(c: Conn) -> i64 { return c.id }\nfn main() throws {\n    let r = take(Conn)\n    println(f\"{r}\")\n}",
        "enum Color { Red, Blue }\n\nfn main() {\n    let c = Color\n}",
    ] {
        let (code, message) = one(source);
        assert_eq!(code, "NK1230", "{source}");
        assert!(message.ends_with("is a type, not a value."), "{message}");
    }
    let made = "struct Tally { sum: i64 }\nimpl Tally {\n    pub fn() -> Tally { return Tally { sum: 0 } }\n}\nfn main() {\n    let make = Tally\n}";
    assert!(
        !findings(made).iter().any(|f| f.code == "NK1230"),
        "{:#?}",
        findings(made)
    );
}

/// **The three withdrawn names are ordinary names again once something declares
/// them** ([ADR-277](../../../docs/specification/adr/adr-277.md) D2).
///
/// This used to be about the opposite: a `fn { … }` declared no parameter list, so
/// its body walked with `a` in scope nowhere, and the automatic names had to be
/// bound from the same function the emitter wrote the parameter list from. Nothing
/// is read off a body now - so `fn { a }` is a lambda of no arguments reaching for
/// a name nothing declares, and `fn (a) { a }` is a lambda whose argument is
/// called `a`.
#[test]
fn a_declared_a_is_an_ordinary_name() {
    let found = findings("fn f(xs: Vec[i64]) {\n    xs.map(fn { a })\n}");
    assert!(
        found.iter().any(|f| f.code == "NK1117"),
        "nothing declares `a` here: {found:#?}"
    );

    assert!(
        findings("fn f(xs: Vec[i64]) {\n    xs.map(fn (a) { a })\n}").is_empty(),
        "and here it is the argument"
    );
}

// --- `self` as a declared name (`NK1119`) ------------------------------------

/// **`self` is the one reserved word the grammar has to accept as a name**, and
/// this is where declaring it is refused
/// ([ADR-298](../../../docs/specification/adr/adr-298.md)).
///
/// Every other reserved word is excluded from the grammar's `NAME` rule, so
/// `let fn = 3` does not parse. `self` cannot be: `self.min` refers to it, and
/// `NAME` is the rule both for declaring a name and for referring to one. The
/// case it takes back is the same C.1 one as the rest - `let self = 3` lowered
/// to `let self = 3;` and `rustc` refused the generated file with *"expected
/// identifier, found keyword `self`"*.
#[test]
fn declaring_a_name_called_self_is_refused() {
    for source in [
        "fn main() { let self = 3 }",
        "fn main() { for self in 0..=3 { } }",
        "fn main() { let f = fn(self) { 1 } }",
        // A struct field, which took a span of its own on `FieldDef` to
        // reach: without one the nearest span this walk had was a
        // statement's, on a different line.
        "struct Bad { self: i64 }",
    ] {
        let found = findings(source);
        let it = found
            .iter()
            .find(|f| f.code == "NK1119")
            .unwrap_or_else(|| panic!("no NK1119 for {source}: {found:#?}"));
        assert!(
            it.message.contains("`self`: that name is reserved"),
            "{it:#?}"
        );
        assert!(
            it.help.is_some(),
            "every error names a way out (Part III C.2): {it:#?}"
        );
    }
}

/// **A parameter named `self` is refused by the grammar**, which is where it
/// turns out to belong: `fn f(self: i64)` never parsed at all, because the
/// receiver rule takes the word and the `: i64` has nowhere to go. It says so
/// in a sentence now rather than *"expected `)`; found `:`"*
/// ([ADR-298](../../../docs/specification/adr/adr-298.md) D4).
#[test]
fn a_parameter_called_self_is_refused_by_the_grammar() {
    let error = parse_to_ast("fn f(self: i64) -> i64 { return 1 }").expect_err("refused");
    let message = format!("{error:#}");
    assert!(
        message.contains("A parameter can't be called `self`"),
        "{message}"
    );
    // The way out is the help, which the finding the refusal carries holds.
    let help = nikaia::testing::diagnostics::refused_finding(&error)
        .and_then(|f| f.help.clone())
        .unwrap_or_default();
    assert!(help.contains("`ref mut self`"), "{message}: {help}");
}

/// And *referring* to `self` is untouched, which is the half that had to keep
/// working: every method body in the repository does it.
#[test]
fn referring_to_self_is_not_refused() {
    let source = "\
struct Tally { n: i64 }
impl Tally {
    pub fn bump(ref mut self) { self.n += 1 }
}
";
    let found = findings(source);
    assert!(
        !found.iter().any(|f| f.code == "NK1119"),
        "`self.n` refers to the receiver: {found:#?}"
    );
}

// --- `as` names a type this language offers (Part I 2.2) ---------------------

/// `NK1122`, and the hole it closes was an **escape hatch nobody decided**
/// ([ADR-285](../../../docs/specification/adr/adr-285.md) D14).
///
/// The target of an `as` went to the language below unread, so a cast named any
/// Rust type at all and was emitted verbatim. Two things followed: a program
/// could hold a value of a type Part I 2.2 has no word for, and `-3 as usize`
/// became 18,446,744,073,709,551,613 — silently, in a language where a
/// conversion that does not fit aborts. The same conversion at an index has
/// reported as an access out of bounds since ADR-285 D1; written by hand it
/// reported nothing at all.
#[test]
fn a_cast_to_a_type_the_page_does_not_offer_is_refused() {
    // `u32` and `u64` left this list at 0.0.250: a program asked
    // (ADR-285 D3).
    for into in ["usize", "isize", "u128", "i8", "i16", "i128"] {
        let (code, message) = one(&format!(
            "fn main() {{ let n: i64 = 3\n let x = n as {into} }}"
        ));
        assert_eq!(code, "NK1122", "{message}");
        assert!(message.contains(into), "it names the type: {message}");
    }
}

/// And every type the page **does** name is accepted, so this is a rule and not
/// a blanket refusal.
///
/// `i32`, `i64`, `u8` and `f64` are the four a conversion narrows between and
/// were never in question; `bool`, `char`, `String` and `&str` are here because
/// the rule is "a type this language offers" and not "a number" — a narrower
/// list would refuse a program for a reason nothing on the page states.
#[test]
fn a_cast_to_a_type_the_page_offers_is_accepted() {
    for into in ["i32", "i64", "u8", "u32", "u64", "f64"] {
        let found = findings(&format!(
            "fn main() {{ let n: i64 = 3\n let x = n as {into} }}"
        ));
        assert!(
            found.iter().all(|f| f.code != "NK1122"),
            "`{into}` is on the page (Part I, 2.2): {:#?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }
}

/// **A `match` arm's tuple pattern binds its parts with the tuple's types**
/// (#522): `(Op::Times, n)` over an `(Op, i64)` makes `n` the `i64`.
#[test]
fn a_tuple_pattern_binds_its_parts_typed() {
    let found = findings(
        "enum Op { Times, Divide }\n\
         fn f(step: (Op, i64)) -> i64 {\n\
         \x20   return match step {\n\
         \x20       (Op::Times, n) => {\n\
         \x20           let b: bool = n\n\
         \x20           1\n\
         \x20       }\n\
         \x20       (Op::Divide, n) => n\n\
         \x20   }\n\
         }\n",
    );
    assert!(
        found
            .iter()
            .any(|f| f.code == "NK1103" && f.message.contains("`i64`")),
        "{found:#?}"
    );
}

/// **An empty list's first `push` gives it its element type** (#523,
/// ADR-135 D2): `rows` below is a list of `(ref String, i64)` for every read
/// after the push.
#[test]
fn an_empty_list_takes_its_element_type_from_its_first_push() {
    let found = findings(
        "fn main() {\n\
         \x20   let n: i64 = 2\n\
         \x20   let mut rows = Vec()\n\
         \x20   rows.push((\"a\", n))\n\
         \x20   for row in rows {\n\
         \x20       let b: bool = row.1\n\
         \x20   }\n\
         }\n",
    );
    assert!(
        found
            .iter()
            .any(|f| f.code == "NK1103" && f.message.contains("`i64`")),
        "{found:#?}"
    );
}

// --- the value of an `if` or a `match` is asked where it goes (#596) -----------

const A_CHOICE_OF_ARMS: &str = "enum Val {\n    Int(i64),\n    Text(String),\n}\n";
/// A `String` bound out of a lent enum is returned as a view (#4500), so the
/// return position is asked with a list.
const A_CHOICE_OF_LISTS: &str = "enum Val {\n    Int(i64),\n    Text(Vec[i64]),\n}\n";

/// A trait method's `String` result is fixed by the trait, so a view in an arm
/// stays refused there; a free function keeps it beside its own text (#4500).
const A_TRAIT_ARM: &str = "trait Show {\n    fn f(ref self, v: ref Val) -> String\n}\n\
     struct H {\n    a: i64,\n}\n\
     impl Show for H {\n    fn f(ref self, v: ref Val) -> String {\n        \
     return match v {\n            Val::Int(n) => f\"{n}\",\n            Val::Text(t) => t,\n        }\n    }\n}\n";

/// **What the caret of `code` stands under** (#107): the text of its span and
/// the line it begins on, counted from 1.
fn under(source: &str, code: &str) -> (String, usize) {
    let found = findings(source);
    let finding = found
        .iter()
        .find(|f| f.code == code)
        .unwrap_or_else(|| panic!("no {code}: {found:#?}"));
    let (start, end) = (finding.span.start as usize, finding.span.end as usize);
    let line = source[..start].matches('\n').count() + 1;
    (source[start..end].to_text(), line)
}

/// The arm, and not the `return match v {` it stands in (#107).
#[test]
fn a_refused_arm_is_pointed_at() {
    let source = "enum Val {\n    Int(i64),\n    Text(Vec[i64]),\n}\n\nfn f(v: ref Val) -> Vec[i64] {\n    \
                  return match v {\n        Val::Int(n) => [n],\n        Val::Text(t) => t,\n    }\n}\n";
    assert_eq!(under(source, "NK1104"), ("t".to_text(), 9));
    let in_a_trait = format!("{A_CHOICE_OF_ARMS}{A_TRAIT_ARM}");
    assert_eq!(under(&in_a_trait, "NK1104"), ("t".to_text(), 15));
}

/// The other arm shapes of #596 point at the arm too (#107).
#[test]
fn every_refused_arm_shape_is_pointed_at() {
    let arms = "match v {{\n        Val::Int(n) => f\"{{n}}\",\n        Val::Text(t) => t,\n    }}";
    let cases = [
        (
            "NK1103",
            format!(
                "fn f(v: ref Val) -> String {{\n    let r: String = {arms}\n    return r\n}}\n"
            ),
        ),
        (
            "NK1102",
            format!(
                "fn g(x: String) -> String {{\n    let mut y = x\n    y.push_str(\"!\")\n    return y\n}}\n\
                 fn f(v: ref Val) -> String {{\n    return g({arms})\n}}\n"
            ),
        ),
        (
            "NK1106",
            format!(
                "struct Row {{\n    text: String,\n}}\n\
                 fn f(v: ref Val) -> Row {{\n    return Row {{ text: {arms} }}\n}}\n"
            ),
        ),
    ];
    for (code, body) in cases {
        let body = body.replace("{{", "{").replace("}}", "}");
        let source = format!("{A_CHOICE_OF_ARMS}{body}");
        assert_eq!(under(&source, code).0, "t", "{code}");
    }
    let (text, line) = under(
        "fn f(c: bool) throws {\n    let r = if c { 1 } else { \"x\" }\n    println(r)\n}\n",
        "NK1245",
    );
    assert_eq!((text.as_str(), line), ("\"x\"", 2));
}

/// A number literal stands where it was written, not at its statement (#602).
#[test]
fn a_refused_number_literal_is_pointed_at() {
    let source = "fn f(c: bool) -> i64 {\n    let y: String = if c { \"a\" } else { 1 }\n    return y.len()\n}\n";
    assert_eq!(under(source, "NK1103"), ("1".to_text(), 2));
}

/// A loop body's value is never used: its tail `if` asks no common type of its
/// arms (#596).
#[test]
fn the_tail_if_of_a_loop_body_is_a_statement() {
    let found = findings(
        "use std::collections\n\n\
         fn main() throws {\n    \
         let mut m: collections::BTreeMap[i64, String] = collections::BTreeMap()\n    \
         let mut n: collections::BTreeMap[i64, i64] = collections::BTreeMap()\n    \
         let xs: Vec[i64] = [1, 2]\n    \
         for x in xs {\n        if x == 1 { m.insert(1, \"a\") } else { n.insert(2, 3) }\n    }\n    \
         let mut i = 0\n    \
         while i < 2 {\n        i += 1\n        if i == 1 { m.insert(1, \"b\") } else if i == 2 { n.insert(2, 4) } else { m.insert(3, \"c\") }\n    }\n    \
         for x in xs {\n        match x {\n            1 => m.insert(1, \"d\"),\n            else => n.insert(2, 5),\n        }\n    }\n    \
         println(f\"{m.len()} {n.len()}\")\n}\n",
    );
    assert!(found.is_empty(), "{found:#?}");
}

/// A condition, an assigned value and an argument are pointed at (#107).
#[test]
fn a_refused_expression_is_pointed_at() {
    let (text, _) = under(
        "fn f(n: i64) throws {\n    if n + 1 {\n        println(\"x\")\n    }\n}\n",
        "NK1108",
    );
    assert_eq!(text, "n + 1");
    let (text, _) = under(
        "fn g(x: i64) -> i64 {\n    return x\n}\nfn f() -> i64 {\n    return g(\"no\")\n}\n",
        "NK1102",
    );
    assert_eq!(text, "\"no\"");
}

/// Text in an `i64` result: the arm is asked as `return s` is.
#[test]
fn an_if_arm_of_the_wrong_type_is_refused_where_the_value_returns() {
    let found =
        findings("fn b(s: ref String, c: bool) -> i64 {\n    return if c { s } else { 1 }\n}\n");
    assert!(
        found.iter().any(|f| f.code == "NK1104"
            && f.message.contains("a view of a `String`")
            && f.message.contains("`i64`")),
        "{found:#?}"
    );
}

/// A view in an arm of a `match` that returns text of its own, helped as the
/// statement form is.
#[test]
fn a_match_arm_that_is_a_view_is_refused_where_the_value_returns() {
    let found = findings(&format!(
        "{A_CHOICE_OF_LISTS}fn f(v: ref Val) -> Vec[i64] {{\n    return match v {{\n        \
         Val::Int(n) => [n],\n        Val::Text(t) => t,\n    }}\n}}\n"
    ));
    let refused: Vec<&Finding> = found.iter().filter(|f| f.code == "NK1104").collect();
    assert_eq!(refused.len(), 1, "{found:#?}");
    assert!(
        refused[0]
            .help
            .as_deref()
            .is_some_and(|h| h.contains(".clone()")),
        "{found:#?}"
    );
    assert!(found.iter().all(|f| f.code == "NK1104"), "{found:#?}");
}

#[test]
fn a_match_arm_that_is_a_view_is_refused_in_an_annotated_let() {
    let found = findings(&format!(
        "{A_CHOICE_OF_ARMS}fn f(v: ref Val) -> String {{\n    let r: String = match v {{\n        \
         Val::Int(n) => f\"{{n}}\",\n        Val::Text(t) => t,\n    }}\n    return r\n}}\n"
    ));
    assert!(found.iter().any(|f| f.code == "NK1103"), "{found:#?}");
    assert!(found.iter().all(|f| f.code == "NK1103"), "{found:#?}");
}

#[test]
fn a_match_arm_that_is_a_view_is_refused_as_an_argument() {
    let found = findings(&format!(
        "{A_CHOICE_OF_ARMS}fn g(x: String) -> String {{\n    let mut y = x\n    y.push_str(\"!\")\n    return y\n}}\n\
         fn f(v: ref Val) -> String {{\n    return g(match v {{\n        Val::Int(n) => f\"{{n}}\",\n        \
         Val::Text(t) => t,\n    }})\n}}\n"
    ));
    assert!(found.iter().any(|f| f.code == "NK1102"), "{found:#?}");
    assert!(found.iter().all(|f| f.code == "NK1102"), "{found:#?}");
}

#[test]
fn a_match_arm_that_is_a_view_is_refused_in_a_field() {
    let found = findings(&format!(
        "{A_CHOICE_OF_ARMS}struct Row {{\n    text: String,\n}}\n\
         fn f(v: ref Val) -> Row {{\n    return Row {{ text: match v {{\n        \
         Val::Int(n) => f\"{{n}}\",\n        Val::Text(t) => t,\n    }} }}\n}}\n"
    ));
    assert!(found.iter().any(|f| f.code == "NK1106"), "{found:#?}");
}

/// Arms that are known and disagree, where nothing asks them.
#[test]
fn arms_that_disagree_with_no_position_are_nk1245() {
    let (code, message) =
        one("fn f(c: bool) throws {\n    let r = if c { 1 } else { \"x\" }\n    println(r)\n}\n");
    assert_eq!(code, "NK1245");
    assert!(message.contains("a view of a `String`"), "{message}");
}

/// An arm that leaves is no value: the other arm's type is the type.
#[test]
fn an_arm_that_returns_gives_no_value() {
    let found = findings(
        "fn f(name: ref String, c: bool) -> i64 {\n    let t = if c { name } else { return 1 }\n    \
         let n: i64 = t\n    return n\n}\n",
    );
    assert!(
        found
            .iter()
            .any(|f| f.code == "NK1103" && f.message.contains("a view of a `String`")),
        "{found:#?}"
    );
    assert!(found.iter().all(|f| f.code == "NK1103"), "{found:#?}");
}

/// **No help asks to write a type that is written** (found after #596): arms
/// of two known types do not meet under any annotation, so where the value
/// stands in an annotated `let`, an assignment to a typed name or a typed
/// list, no finding asks for `let x: T = …`.
#[test]
fn arms_that_disagree_under_a_written_type_ask_for_no_annotation() {
    for body in [
        "let y: i64 = if c { 1 } else { \"x\" }\n    return y",
        "let mut y: i64 = 0\n    y = if c { true } else { 1.5 }\n    return y",
        "let y: Vec[i64] = [if c { true } else { 2.5 }]\n    return y.len()",
        "let y: i64 = match c { true => true, false => 2.5 }\n    return y",
    ] {
        let source = format!("fn f(c: bool) -> i64 {{\n    {body}\n}}\n");
        let found = findings(&source);
        assert!(!found.is_empty(), "{body} is refused");
        for f in &found {
            let help = f.help.clone().unwrap_or_default();
            assert!(
                !help.contains("let x: T") && !help.contains("write the type down"),
                "{body}: {} asks to write the type: {help}",
                f.code
            );
        }
    }
}

// --- an open-number arm beside a typed one is asked where it goes (#600) ------

/// `let s: String = 3` is NK1103; so is a `1` standing as an arm beside text.
#[test]
fn an_open_number_arm_under_written_text_is_refused() {
    let source = "fn f(c: bool) -> i64 {\n    let y: String = if c { \"a\" } else { 1 }\n    \
                  return y.bytes.len()\n}\n\nfn main() throws {\n    println(f\"{f(true)}\")\n}\n";
    assert_eq!(one(source).0, "NK1103");
    assert_eq!(
        one("fn main() throws {\n    let s: String = 3\n    println(s)\n}\n").0,
        "NK1103"
    );
}

#[test]
fn an_open_number_arm_into_a_return_or_an_argument_is_refused() {
    let returned = "fn f(c: bool) -> String {\n    return if c { \"a\" } else { 1 }\n}\n";
    assert_eq!(one(returned).0, "NK1104");
    let passed = "fn g(s: String) -> String {\n    return s\n}\n\n\
                  fn f(c: bool) -> String {\n    return g(if c { \"a\" } else { 1 })\n}\n";
    assert_eq!(one(passed).0, "NK1102");
}

#[test]
fn number_arms_under_a_number_still_pass() {
    for source in [
        "fn f(c: bool) -> i64 {\n    let y: i64 = if c { 1 } else { 2 }\n    return y\n}\n",
        // A float arm is written with a decimal point (Part I 2.4, #703).
        "fn f(c: bool) -> f64 {\n    let y: f64 = if c { 1.5 } else { 2.0 }\n    return y\n}\n",
    ] {
        assert!(findings(source).is_empty(), "{:#?}", findings(source));
    }
}

/// A name of an open number as the arm is #554's refusal, with the `let`'s code.
#[test]
fn a_name_of_an_open_number_as_an_arm_is_refused() {
    let source = "fn f(c: bool) -> String {\n    let n = 12\n    \
                  let y: String = if c { \"a\" } else { n }\n    return y\n}\n";
    assert_eq!(one(source).0, "NK1103");
}

/// **An empty body hands back nothing** (#704): `fn me(ref self) -> Row { }`
/// was accepted, and `rustc` said *mismatched types*. It is told as a body
/// whose last statement is not a value.
#[test]
fn an_empty_body_with_a_result_is_refused() {
    let (code, message) = one("struct Row { n: i64 }\n\
         impl Row {\n\
         \x20   fn me(ref self) -> Row { }\n\
         }\n\
         fn main() { }\n");
    assert_eq!(code, "NK1104");
    assert_eq!(
        message,
        "This function returns `()`, but it's declared to return `Row`."
    );
}
