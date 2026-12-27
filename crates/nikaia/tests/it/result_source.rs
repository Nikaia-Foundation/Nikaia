//! **A result points into at most one parameter, and the body says which**
//! ([ADR-tether-v1](../../docs/specification/adr/adr-tether-v1.md) D25, D26; Part I 6.6;
//! #580).
//!
//! Three parts. The first is what is accepted now that a function with several
//! views is judged by its ways out and not by its signature. The second is the
//! dangle attempts that stay `NK2302`: two parameters on the ways out, in every
//! shape the walk follows a view through. The third is the one behaviour change
//! the owner has not confirmed (`plain_string_longest_is_refused_since_d25`),
//! kept in a test of its own so it is easy to find and to revert.
//!
//! What the lowering writes for the accepted cases (the lifetime on the source
//! only, `'static` for none, the ledger's `ref(a)`) is the emitter's and the
//! ledger's, #580 steps 5 and 6. Every accepted program is also compiled with
//! `rustc`: a program the checker accepts and `rustc` refuses is a compiler
//! defect (Part III C.1).
//!
//! The cases that need no Rust API are test programs now (#585):
//! `tests/compiler/tests/views_result_source_accepted.nika`,
//! `views_result_source_dangle.nika` and
//! `views_trait_impl_result_marks_each_parameter.nika`.

use crate::common;
use nikaia::testing::check::{self, Finding};
use nikaia::testing::contracts::STD;
use nikaia::testing::emit::{Build, emit_program};
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn all_findings(source: &str) -> Vec<Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let library = nikaia_compiler::ledger::read(STD).expect("std's shipped ledger parses");
    check::check(&parsed, &own, &library)
        .findings
        .into_iter()
        .filter(|f| f.code == "NK2302")
        .collect()
}

/// The refusals that say a result may point into two parameters: D25's
/// message, D26's for a declaration and for a trait impl.
fn result_findings(source: &str) -> Vec<Finding> {
    all_findings(source)
        .into_iter()
        .filter(|f| {
            f.message.contains("whose data it gets")
                || f.message.contains("implements a trait method")
        })
        .collect()
}

/// Whether some function's ledger entry names two or more parameters as its
/// result's sources (ADR-views-v5 D8): the walk followed the view to both.
fn two_sources(source: &str) -> bool {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    own.functions.values().any(|c| c.borrows.len() >= 2)
}

fn lowered(source: &str) -> String {
    let parsed = parse_to_ast(source).expect("the source parses");
    emit_program(&parsed, Build::default())
        .expect("the source lowers")
        .rust
}

/// Lower and compile as a library: an accepted program whose Rust `rustc`
/// refuses is a compiler defect (Part III C.1), so every accepted case here
/// goes through it.
fn compiled(purpose: &str, source: &str) {
    let rust = lowered(source);
    let dir = common::scratch_dir(purpose);
    let file = dir.join("lowered.rs");
    std::fs::write(&file, &rust).expect("write the Rust");
    let out = common::compile(
        &file,
        &[
            "--crate-type",
            "lib",
            "--emit=metadata",
            "-o",
            dir.join("lowered.rmeta").to_str().expect("utf-8 path"),
        ],
    );
    assert!(
        out.status.success(),
        "the lowering of {purpose} does not compile:\n{}\n--- the Rust ---\n{rust}",
        String::from_utf8_lossy(&out.stderr),
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A lifetime is a tick and a name (`'a`, `'static`), and Part III C.2 keeps
/// both out of a message: the language below is not spoken to the author.
fn says_a_lifetime(text: &str) -> bool {
    let bytes = text.as_bytes();
    text.to_lowercase().contains("lifetime")
        || bytes.windows(3).any(|w| {
            (w[0] == b' ' || w[0] == b'(' || w[0] == b'<' || w[0] == b'&')
                && w[1] == b'\''
                && w[2].is_ascii_lowercase()
        })
}

// --- accepted ------------------------------------------------------------------

/// One way out a parameter, the other a view of a buffer the body made (a rustc refusal before D25).
#[test]
fn a_or_local_buffer_is_accepted() {
    let source = r#"fn name_or_made(a: ref String, b: ref String) -> ref String {
    if a.len() > 3 {
        return a
    }
    let s = f"{b}!"
    return ref s
}
"#;
    let found = all_findings(source);
    assert!(found.is_empty(), "{found:#?}");
    compiled("a_or_local_buffer_is_accepted", source);
}

// --- what stays NK2302 ---------------------------------------------------------

/// ADR-views-v5 D8: a call handing back a view of its arguments makes no buffer, so
/// `longest(longest(x, y), z)` points into all three and takes no keep; and a
/// method's result may point into its receiver and a parameter at once.
#[test]
fn nested_call_and_receiver_with_a_parameter_lower() {
    let source = r#"fn longest(a: ref String, b: ref String) -> ref String {
    if a.len() >= b.len() {
        return a
    }
    return b
}
struct Holder { name: String }
impl Holder {
    fn pick(ref self, other: ref String) -> ref String {
        if self.name.len() >= other.len() {
            return self.name
        }
        return other
    }
}
pub fn three(x: ref String, y: ref String, z: ref String) -> ref String {
    return longest(longest(x, y), z)
}
pub fn use_all() -> i64 {
    let x = f"ab"
    let y = f"abc"
    let z = f"a"
    let h = Holder { name: f"abcd" }
    let r = longest(longest(x, y), z)
    return three(x, y, z).len() + r.len() + h.pick(y).len() + x.len()
}
"#;
    let found = all_findings(source);
    assert!(found.is_empty(), "{found:#?}");
    compiled("nested_call_and_receiver_with_a_parameter_lower", source);
    let rust = lowered(source);
    assert!(!rust.contains("Keep::new"), "{rust}");
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let three = own.functions.get("three").expect("an entry");
    assert_eq!(three.borrows, vec!["x", "y", "z"]);
    let pick = own.functions.get("Holder::pick").expect("an entry");
    assert_eq!(pick.borrows, vec!["self", "other"]);
}

#[test]
fn lambda_is_accepted() {
    let source = r#"fn via_lambda(a: ref String, b: ref String) -> ref String {
    let pick = fn() { b }
    if a.len() > 2 {
        return a
    }
    return pick()
}
"#;
    let found = result_findings(source);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn function_type_is_accepted() {
    let source = r#"fn apply(f: fn(ref String, ref String) -> ref String sync) -> i64 {
    return 1
}
"#;
    let found = result_findings(source);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn trait_decl_is_accepted() {
    let source = r#"trait Chooses {
    fn choose(a: ref String, b: ref String) -> ref String
}

// --- the one behaviour change the owner has not confirmed -----------------------

/// **OPEN POINT of the review of #580, kept apart so it can be reverted.**
///
/// `fn longest(a: String, b: String) -> ref String` compiled before D25: two
/// parameters lowered as views (ADR-tether-v1 D24) shared one lifetime in the
/// emitter, which is the union tethering D25 rejects, while the same function
/// written with `ref` was refused. D25 as written refuses both. The owner has
/// not yet confirmed that a program that compiled is refused; to keep it, delete
/// this test and make D24 parameters count only when written `ref`.
"#;
    let found = result_findings(source);
    assert!(found.is_empty(), "{found:#?}");
}

// --- the one behaviour change the owner has not confirmed -----------------------

/// **OPEN POINT of the review of #580, kept apart so it can be reverted.**
///
/// `fn longest(a: String, b: String) -> ref String` compiled before D25: two
/// parameters lowered as views (ADR-tether-v1 D24) shared one lifetime in the
/// emitter, which is the union tethering D25 rejects, while the same function
/// written with `ref` was refused. D25 as written refuses both. The owner has
/// not yet confirmed that a program that compiled is refused; to keep it, delete
/// this test and make D24 parameters count only when written `ref`.
#[test]
fn plain_string_longest_is_accepted_since_adr353() {
    let source = r#"fn longest(a: String, b: String) -> ref String {
    if a.len() >= b.len() {
        return ref a
    }
    return ref b
}

// --- the lowering and the ledger: #580 steps 5 and 6 ---------------------------

/// The signature names the lifetime on the source only.
"#;
    let found = result_findings(source);
    assert!(found.is_empty(), "{found:#?}");
}

// --- the lowering and the ledger: #580 steps 5 and 6 ---------------------------

/// The signature names the lifetime on the source only.
#[test]
fn the_lowered_signature_names_the_source_only() {
    let rust = lowered(
        "fn pick(a: ref String, b: ref String) -> ref String {\n    if a.len() > 3 {\n        return a\n    }\n    return a.trim()\n}\n",
    );
    assert!(
        rust.contains("fn pick<'r>(a: &'r str, b: &str) -> &'r str"),
        "{rust}"
    );
}

/// A method hands back its parameter: the lifetime is on the parameter, not
/// on the receiver elision would have taken.
#[test]
fn a_method_signature_names_the_parameter_not_the_receiver() {
    let rust = lowered(
        "struct Summary { label: ref String }\nimpl Summary {\n    fn pick(ref self, name: ref String) -> ref String sync {\n        return name\n    }\n}\n",
    );
    assert!(rust.contains("name: &'r str) -> &'r str"), "{rust}");
    assert!(!rust.contains("&'r self"), "{rust}");
}

/// Only literals handed back: `'static`, and a caller may change `b` after.
#[test]
fn literals_only_lowers_to_static() {
    let rust = lowered(
        "fn kind(a: ref String, b: ref String) -> ref String {\n    if a.len() > b.len() {\n        return \"long\"\n    }\n    return \"short\"\n}\n",
    );
    assert!(rust.contains("-> &'static str"), "{rust}");
    assert!(!rust.contains("<'p>"), "{rust}");
}

/// A parameter written `String` and only read is a source like any other.
#[test]
fn plain_parameters_lowered_as_views_name_the_source_only() {
    let rust = lowered("fn first_of(a: String, b: String) -> ref String {\n    return ref a\n}\n");
    assert!(
        rust.contains("fn first_of<'r>(a: &'r str, b: &str) -> &'r str"),
        "{rust}"
    );
}

/// The ledger writes the answer, `-> String from a`, and not every view.
#[test]
fn the_ledger_names_the_source() {
    let parsed =
        parse_to_ast("fn pick(a: ref String, b: ref String) -> ref String {\n    return a\n}\n")
            .expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let contract = own.functions.get("pick").expect("pick has an entry");
    assert_eq!(contract.borrows, vec!["a".to_text()]);
}

// --- holes the review found: a view that reaches a second parameter by a way the
// walk has to follow, each one found (ADR-views-v5 D8) -------------------------------------------

/// A copy of a value whose type is not known may hold views: it reaches what the value did.
#[test]
fn hole_clone_of_an_unknown_type() {
    let source = r#"fn f(a: ref String, b: ref String) -> ref String {
    if a.len() > 9 {
        return a
    }
    let t = (b, 1)
    let u = t.clone()
    return u.0
}
"#;
    assert!(result_findings(source).is_empty());
    assert!(two_sources(source), "the walk lost a source");
}

/// `p.clone()` with `p: ref Pair`: the copy is a `Pair`, whose view is still `p`'s.
#[test]
fn hole_clone_of_a_ref_to_a_struct_of_views() {
    let source = r#"struct Pair { l: ref String, n: i64 }
fn f(p: ref Pair, a: ref String) -> ref String {
    if a.len() > 9 {
        return a
    }
    let q = p.clone()
    return q.l
}
"#;
    assert!(result_findings(source).is_empty());
    assert!(two_sources(source), "the walk lost a source");
}

/// `self` by value of a struct of views is a source.
#[test]
fn hole_a_subject_taken_by_value_that_holds_views() {
    let source = r#"struct Pair { l: ref String, n: i64 }
impl Pair {
    fn left(self, a: ref String) -> ref String {
        if a.len() > 9 {
            return a
        }
        return self.l
    }
}
"#;
    assert!(result_findings(source).is_empty());
    assert!(two_sources(source), "the walk lost a source");
}

/// An option written as a view is a parameter and a source.
#[test]
fn hole_a_view_option() {
    let source = r#"fn f(a: ref String; sep: ref String = ",") -> ref String {
    if a.len() > 9 {
        return a
    }
    return sep
}
"#;
    assert!(result_findings(source).is_empty());
    assert!(two_sources(source), "the walk lost a source");
}

/// `fn() -> ref String` says nothing about whose data the result is, and has nothing to be elided from.
#[test]
fn a_function_type_that_takes_no_view_and_hands_one_back() {
    let source = r#"fn f(g: fn() -> ref String sync, a: ref String) -> ref String {
    if a.len() > 9 {
        return a
    }
    return g()
}
"#;
    let found = all_findings(source);
    assert!(!found.is_empty(), "accepted, and it should not be");
    for finding in &found {
        let shown = nikaia::testing::diagnostics::render_finding(finding, "p.nika", source);
        assert!(!says_a_lifetime(&shown), "{shown}");
    }
}

// --- accepted shapes the review found failing in rustc ------------------------------

/// A view of a text the body formats, beside a view of a parameter.
#[test]
fn a_formatted_text_beside_a_parameter_is_kept() {
    let source = r#"fn name_or_made(a: ref String, b: ref String) -> ref String {
    if a.len() > 3 {
        return a
    }
    let s = f"{b}!"
    return ref s
}
"#;
    let found = all_findings(source);
    assert!(found.is_empty(), "{found:#?}");
    compiled("a_formatted_text_beside_a_parameter_is_kept", source);
}

// --- the message: Part III's catalogue row, reproduced -------------------------------

/// The reproduction of the `NK2302` row for a result that points into two
/// parameters: the headline, a caret under each way out named with its
/// parameter, the note and both ways out. No word of the language below.
#[test]
fn longest_is_accepted_since_adr353() {
    let source = "fn longest(a: ref String, b: ref String) -> ref String {\n    if a.len() >= b.len() {\n        return a\n    }\n    return b\n}\n";
    let found = result_findings(source);
    assert!(found.is_empty(), "{found:#?}");
}

/// A declaration with no body and two views points into both (ADR-views-v5 D8).
#[test]
fn a_declaration_with_two_views_is_accepted() {
    let source = "trait Picks {\n    fn pick(a: ref String, b: ref String) -> ref String\n}\n";
    let found = result_findings(source);
    assert!(found.is_empty(), "{found:#?}");
}

/// Write a two-file package and read it: `(directory, program)`.
fn package(
    name: &str,
    files: &[(&str, &str)],
) -> (std::path::PathBuf, nikaia::testing::modules::Program) {
    let dir = common::scratch_dir(&format!("result-source-{name}"));
    for (file, contents) in files {
        std::fs::write(dir.join(file), contents).expect("write the file");
    }
    let program =
        nikaia::testing::modules::Program::read(&dir.join("main.nika")).expect("the package reads");
    (dir, program)
}

/// The result refusals of every file of a package.
fn package_findings(program: &nikaia::testing::modules::Program) -> Vec<Finding> {
    let library = nikaia_compiler::ledger::read(STD).expect("std's shipped ledger parses");
    let packages = program.package_names();
    program
        .units
        .iter()
        .flat_map(|unit| {
            check::check_program(&unit.parsed, &program.contracts, &library, &packages).findings
        })
        .filter(|f| f.code == "NK2302")
        .collect()
}

/// Lower the package and compile it: an accepted package whose Rust `rustc`
/// refuses is a compiler defect (Part III C.1).
fn package_compiled(
    purpose: &str,
    dir: &std::path::Path,
    program: &nikaia::testing::modules::Program,
) {
    let lowered = program
        .emit_reading(Build::default(), &common::reads())
        .expect("the package lowers");
    let file = dir.join("program.rs");
    std::fs::write(&file, &lowered.rust).expect("write the Rust");
    let out = common::compile(
        &file,
        &[
            "--crate-type",
            "bin",
            "-o",
            dir.join("program").to_str().expect("utf-8 path"),
        ],
    );
    assert!(
        out.status.success(),
        "the lowering of {purpose} does not compile:\n{}\n--- the Rust ---\n{}",
        String::from_utf8_lossy(&out.stderr),
        lowered.rust,
    );
}

/// ADR-views-v5 D8, D10 across files: a caller reads the callee's per-view
/// `returns` off the ledger, and a view out of one field keeps that field's
/// source alone.
#[test]
fn per_view_sources_are_read_across_files() {
    let helper = "pub struct Pair { pub left: ref String, pub right: ref String }\n\
        pub fn pair(a: ref String, b: ref String) -> Pair {\n    return Pair { left: a, right: b }\n}\n";
    let main = "fn swapped(x: ref String, y: ref String) -> Pair {\n    let p = pair(x, y)\n    return Pair { left: p.right, right: p.left }\n}\n\
        fn main() throws {\n    let x = \"hello\"\n    let y = \"hi\"\n    let t = swapped(x, y)\n    println(f\"{t.left} {t.right}\")\n}\n";
    let (dir, program) = package("per-view", &[("helper.nika", helper), ("main.nika", main)]);
    let found = package_findings(&program);
    assert!(found.is_empty(), "{found:#?}");
    let pair = program.contracts.functions.get("pair").expect("pair");
    assert_eq!(pair.returns, "left: from a, right: from b");
    let swapped = program.contracts.functions.get("swapped").expect("swapped");
    assert_eq!(swapped.returns, "left: from y, right: from x");
    package_compiled("per_view_sources_are_read_across_files", &dir, &program);
    let _ = std::fs::remove_dir_all(dir);
}

const HELPER: &str = "pub struct Txt { pub n: ref String }\n\
     pub fn mk(x: ref String) -> Txt {\n    return Txt { n: x }\n}\n";

/// **A struct of views another file declares is judged like one declared here**
/// (B12): a result holding the views of `a` on one way out and of `b` on
/// another points into both (ADR-views-v5 D8), and compiles.
#[test]
fn a_foreign_struct_result_with_two_sources_is_accepted() {
    let main = "fn hole(a: ref String, b: ref String) -> Txt {\n    if a.len() > 9 {\n        return Txt { n: a }\n    }\n    return mk(b)\n}\n\
        fn main() throws {\n    let x = \"hello\"\n    let y = \"hi\"\n    let t = hole(x, y)\n    println(t.n)\n}\n";
    let (dir, program) = package("xfile-two", &[("helper.nika", HELPER), ("main.nika", main)]);
    let found = package_findings(&program);
    assert!(found.is_empty(), "{found:#?}");
    package_compiled("a_foreign_struct_result_with_two_sources", &dir, &program);
    let _ = std::fs::remove_dir_all(dir);
}

/// …and a struct of views of one parameter on every way out is accepted and compiles.
#[test]
fn a_foreign_struct_result_with_one_source_is_accepted() {
    let main = "fn hole(a: ref String, b: ref String) -> Txt {\n    if b.len() > 9 {\n        return mk(a)\n    }\n    return Txt { n: a }\n}\n\
        fn main() throws {\n    let x = \"hello\"\n    let y = \"hi\"\n    let t = hole(x, y)\n    println(t.n)\n}\n";
    let (dir, program) = package("xfile-one", &[("helper.nika", HELPER), ("main.nika", main)]);
    let found = package_findings(&program);
    assert!(found.is_empty(), "{found:#?}");
    package_compiled("xfile-one", &dir, &program);
    let _ = std::fs::remove_dir_all(dir);
}

/// A struct of another file that holds no view is no source: two view
/// parameters beside it are accepted (the shape of `bt_named`) and compile.
#[test]
fn a_foreign_struct_without_views_is_accepted() {
    let helper = "pub struct Pair { pub n: String, pub k: i64 }\n";
    let main = "fn both(a: ref String, b: ref String) -> Pair {\n    return Pair { n: a.clone(), k: b.len() }\n}\n\
        fn main() throws {\n    let x = \"hello\"\n    let y = \"hi\"\n    let t = both(x, y)\n    println(t.n)\n}\n";
    let (dir, program) = package(
        "xfile-plain",
        &[("helper.nika", helper), ("main.nika", main)],
    );
    let found = package_findings(&program);
    assert!(found.is_empty(), "{found:#?}");
    package_compiled("xfile-plain", &dir, &program);
    let _ = std::fs::remove_dir_all(dir);
}

/// ADR-views-v5 D8: each view field has a lifetime of its own, so a caller that
/// keeps `pair(x, y).left` may give `y` a new value while it uses the view
/// (#614, To build 3).
#[test]
fn a_view_field_outlives_the_other_parameter() {
    let source = r#"struct Pair { left: ref String, right: ref String }
fn pair(a: ref String, b: ref String) -> Pair {
    return Pair { left: a, right: b }
}
pub fn keep_left() -> String {
    let x = f"left"
    let mut y = f"right"
    let l = pair(x, y).left
    y = f"replaced"
    return f"{l} {y}"
}
"#;
    let rust = lowered(source);
    assert!(rust.contains("struct Pair<'a, 'a1>"), "{rust}");
    assert!(rust.contains("-> Pair<'r, 'r1>"), "{rust}");
    compiled("a_view_field_outlives_the_other_parameter", source);
}

// ---- ADR-views-v5 D9: giving an argument up, and changing it in place ----

const LONGEST: &str = r#"fn longest(a: ref String, b: ref String) -> ref String {
    if a.len() >= b.len() {
        return a
    }
    return b
}
"#;

fn changed_under(source: &str) -> Vec<Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let library = nikaia_compiler::ledger::read(STD).expect("std's shipped ledger parses");
    check::check(&parsed, &own, &library)
        .findings
        .into_iter()
        .filter(|f| f.code == "NK2305")
        .collect()
}

/// D3: `y` given a new value while `r` may still point into it. The old text
/// lives on under its own binding, with no copy, and no `mut` is left over.
#[test]
fn a_reassigned_argument_keeps_its_old_data_for_the_view() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let mut y = \"short\"
    let r = longest(x, y)
    y = \"replaced\"
    return f\"{{r}} {{y}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    let rust = lowered(&source);
    assert!(rust.contains("let y = \"replaced\""), "{rust}");
    assert!(!rust.contains("let mut y"), "{rust}");
    assert!(!rust.contains("y.clone()"), "{rust}");
    compiled(
        "a_reassigned_argument_keeps_its_old_data_for_the_view",
        &source,
    );
}

/// D3: the new value is changed afterwards, so its binding is `mut`; the
/// change is to the new data, which no view points into.
#[test]
fn a_reassigned_argument_may_be_changed_afterwards() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = f\"ab\"
    let mut y = f\"short\"
    let r = longest(x, y)
    y = f\"re\"
    y.push_str(\"placed\")
    return f\"{{r}} {{y}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    let rust = lowered(&source);
    assert!(
        rust.contains("let mut y = nikaia_std::block::Text::from(\"re\")"),
        "{rust}"
    );
    compiled("a_reassigned_argument_may_be_changed_afterwards", &source);
}

/// D3 with ADR-views-v5: a view of an element, the list given a new value.
#[test]
fn a_reassigned_list_keeps_the_element_a_view_points_into() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let mut ys = [\"short\"]
    let r = longest(x, ys[0])
    let e = ys[0]
    ys = [\"other\"]
    return f\"{{r}} {{e}} {{ys[0]}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    compiled(
        "a_reassigned_list_keeps_the_element_a_view_points_into",
        &source,
    );
}

/// D3: the end of the argument's scope; its buffer goes into the frame's keep.
#[test]
fn an_argument_whose_scope_ends_lives_in_the_keep() {
    let source = format!(
        "{LONGEST}pub fn outer(x: ref String) -> String {{
    let mut r: ref String = \"none\"
    if x.len() > 0 {{
        let y = f\"short\"
        r = longest(x, y)
    }}
    return f\"{{r}}\"
}}
"
    );
    let rust = lowered(&source);
    assert!(rust.contains("__keep_frame.put("), "{rust}");
    compiled("an_argument_whose_scope_ends_lives_in_the_keep", &source);
}

/// D3: an argument moved into a function that only reads it.
#[test]
fn an_argument_moved_into_a_reading_function() {
    let source = format!(
        "{LONGEST}fn size(s: String) -> i64 {{
    return s.len()
}}
pub fn both() -> String {{
    let x = \"ab\"
    let y = \"short\"
    let r = longest(x, y)
    let n = size(y)
    return f\"{{r}} {{n}}\"
}}
"
    );
    compiled("an_argument_moved_into_a_reading_function", &source);
}

/// D4: Part I 6.6's example, refused at the change with every part.
#[test]
fn a_change_in_place_under_a_view_is_nk2305() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let mut y = \"short\"
    let r = longest(x, y)
    y.push_str(\"er\")
    return f\"{{r}}\"
}}
"
    );
    let found = changed_under(&source);
    assert_eq!(found.len(), 1, "{found:?}");
    let f = &found[0];
    assert!(
        f.message.contains("`y`") && f.message.contains("`r`"),
        "{}",
        f.message
    );
    assert!(
        !f.message.contains("live") && !f.message.contains("lifetime"),
        "{}",
        f.message
    );
    assert_eq!(f.labels.len(), 3, "{:?}", f.labels);
    assert!(
        f.labels.iter().any(|l| l.text.contains("`longest`")),
        "{:?}",
        f.labels
    );
    assert!(
        f.notes.iter().any(|n| n.contains("return b")),
        "{:?}",
        f.notes
    );
    let help = f.help.clone().unwrap_or_default();
    assert!(
        help.contains("before this change") && help.contains(".clone()"),
        "{help}"
    );
}

/// D4: the same change after the last use of the view is accepted.
#[test]
fn a_change_after_the_last_use_compiles() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let mut y = \"short\"
    let r = longest(x, y)
    let said = f\"{{r}}\"
    y.push_str(\"er\")
    return f\"{{said}} {{y}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    compiled("a_change_after_the_last_use_compiles", &source);
}

/// D4 with ADR-views-v5: an element view, and a change inside a loop that uses the
/// view on its next round.
#[test]
fn a_change_under_an_element_view_or_in_a_loop_is_nk2305() {
    let element = "pub fn first() -> String {
    let mut ys = [f\"short\"]
    let e = ys[0]
    ys.push(f\"x\")
    return f\"{e}\"
}
";
    assert_eq!(changed_under(element).len(), 1);
    let looping = format!(
        "{LONGEST}pub fn twice() throws {{
    let x = \"ab\"
    let mut y = \"short\"
    let r = longest(x, y)
    for i in 0..<2 {{
        println(r)
        y.push_str(\"er\")
    }}
}}
"
    );
    let found = changed_under(&looping);
    assert_eq!(found.len(), 1);
    // The use on the next round is `println(r)`, not the `for` line.
    let used = found[0]
        .labels
        .iter()
        .find(|l| l.text.contains("used here"))
        .expect("a use label");
    assert!(
        looping[used.span.start as usize..].starts_with("println(r)"),
        "{:?}",
        &looping[used.span.start as usize..]
    );
}

/// D3: `y` given a new value inside a nested block while `r`, made outside,
/// is used afterwards. `y` lives in the frame's keep from its `let`; no copy.
#[test]
fn a_reassignment_in_a_nested_block_keeps_the_old_data() {
    let source = format!(
        "{LONGEST}pub fn both(c: bool) -> String {{
    let x = \"ab\"
    let mut y = \"short\"
    let r = longest(x, y)
    if c {{
        y = \"replaced\"
    }}
    return f\"{{r}} {{y}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    let rust = lowered(&source);
    assert!(rust.contains("__keep_frame.put("), "{rust}");
    assert!(!rust.contains("y.clone()"), "{rust}");
    compiled(
        "a_reassignment_in_a_nested_block_keeps_the_old_data",
        &source,
    );
    // `--tethers` says where the old text lives.
    let dir = std::env::temp_dir().join(format!("nikaia-nested-give-up-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let file = dir.join("nested.nika");
    std::fs::write(&file, &source).expect("the source is written");
    let shown = std::process::Command::new(env!("CARGO_BIN_EXE_nikaia"))
        .arg("--tethers")
        .arg("lower")
        .arg(&file)
        .output()
        .expect("nikaia runs");
    let _ = std::fs::remove_dir_all(&dir);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&shown.stdout),
        String::from_utf8_lossy(&shown.stderr)
    );
    assert!(
        text.contains("`y` lives in a keep of this function"),
        "{text}"
    );
}

/// D3 in a loop: the reassignment on each round, the view used after it.
#[test]
fn a_reassignment_in_a_loop_keeps_the_old_data() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let mut y = \"short\"
    let r = longest(x, y)
    for i in 0..<3 {{
        y = f\"round {{i}}\"
    }}
    return f\"{{r}} {{y}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    compiled("a_reassignment_in_a_loop_keeps_the_old_data", &source);
}

/// Step 3 of #614: a field whose sources are a union (`ref(a | b)`) takes one
/// lifetime over its group; a field of a third parameter keeps its own.
#[test]
fn a_union_field_takes_one_lifetime_over_its_group() {
    let source = r#"struct Pick {
    best: ref String,
    other: ref String,
}

fn pick(a: ref String, b: ref String, c: ref String) -> Pick {
    if a.len() >= b.len() {
        return Pick { best: a, other: c }
    }
    return Pick { best: b, other: c }
}

pub fn run() -> String {
    let x = f"ab"
    let y = f"short"
    let mut z = f"zed"
    let best = pick(x, y, z).best
    z = f"replaced"
    return f"{best} {z}"
}
"#;
    let rust = lowered(source);
    assert!(rust.contains("fn pick<'r, 'r1>("), "{rust}");
    assert!(rust.contains("-> Pick<'r, 'r1>"), "{rust}");
    compiled("a_union_field_takes_one_lifetime_over_its_group", source);
}

// ---- ADR-views-v5 D9: handing the data to a new owner; D3: a move into a local ----

const TAKE: &str = r#"fn take(s: String) -> i64 {
    let mut v: Vec[String] = []
    v.push(s)
    return v.len()
}
fn show(s: ref String) -> i64 {
    return s.len()
}
"#;

/// D6: `take` keeps `y` while `r` still reads it: refused at the call, with
/// the hand-over label and both ways out.
#[test]
fn a_hand_over_under_a_view_is_nk2305() {
    let source = format!(
        "{LONGEST}{TAKE}pub fn both() -> String {{
    let x = f\"ab\"
    let y = f\"short\"
    let r = longest(x, y)
    let n = take(y)
    return f\"{{r}} {{n}}\"
}}
"
    );
    let found = changed_under(&source);
    assert_eq!(found.len(), 1, "{found:?}");
    let f = &found[0];
    assert!(
        f.message.contains("`take` gets `y`") && f.message.contains("`r`"),
        "{}",
        f.message
    );
    assert!(
        f.labels
            .iter()
            .any(|l| l.main && l.text == "`take` keeps `y` and may change or discard it"),
        "{:?}",
        f.labels
    );
    assert!(
        f.labels.iter().any(|l| l.text == "`r` is read here"),
        "{:?}",
        f.labels
    );
    let help = f.help.clone().unwrap_or_default();
    assert!(
        help.contains("`take(y.clone())`") && help.contains("`let r = longest(x, y).clone()`"),
        "{help}"
    );
}

/// D6: `push` keeps its value (`keeps = ["value"]`); the receiver shifts the
/// index by one. `y` is text of its own: a literal is lent to a list of views.
#[test]
fn a_push_under_a_view_is_nk2305() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let mut y = String()
    y.push_str(\"short\")
    let r = longest(x, y)
    let mut v: Vec[String] = []
    v.push(y)
    return f\"{{r}} {{v.len()}}\"
}}
"
    );
    let found = changed_under(&source);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("`push` gets `y`"),
        "{}",
        found[0].message
    );
}

/// D6: after the last use of the view the hand-over compiles; a view
/// parameter is no hand-over.
#[test]
fn a_hand_over_after_the_last_use_or_to_a_view_compiles() {
    let source = format!(
        "{LONGEST}{TAKE}pub fn both() -> String {{
    let x = \"ab\"
    let y = \"short\"
    let r = longest(x, y)
    let said = f\"{{r}}\"
    let n = take(y)
    return f\"{{said}} {{n}}\"
}}
pub fn shown() -> String {{
    let x = \"ab\"
    let y = \"short\"
    let r = longest(x, y)
    let n = show(y)
    return f\"{{r}} {{n}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    compiled(
        "a_hand_over_after_the_last_use_or_to_a_view_compiles",
        &source,
    );
}

/// D3: a move into a local while the view is used keeps the old buffer.
#[test]
fn a_move_into_a_local_keeps_the_data() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let y = \"short\"
    let r = longest(x, y)
    let z = y
    let said = f\"{{r}}\"
    return f\"{{said}} {{z}}\"
}}
"
    );
    assert!(changed_under(&source).is_empty());
    let rust = lowered(&source);
    assert!(!rust.contains("y.clone()"), "{rust}");
    compiled("a_move_into_a_local_keeps_the_data", &source);
}

/// D3 and D4: the local the value moved into is followed; changing it in
/// place is `NK2305`, naming `z` and `r`.
#[test]
fn a_change_to_the_local_moved_into_is_nk2305() {
    let source = format!(
        "{LONGEST}pub fn both() -> String {{
    let x = \"ab\"
    let y = \"short\"
    let r = longest(x, y)
    let mut z = y
    z.push_str(\"!\")
    return f\"{{r}} {{z}}\"
}}
"
    );
    let found = changed_under(&source);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("`z`") && found[0].message.contains("`r`"),
        "{}",
        found[0].message
    );
}

// ---- ADR-views-v5 D10: a pub type keeps a place per view field ----

const PUB_PAIR: &str = "pub struct Pair { pub left: ref String, pub right: ref String }\n\
     pub fn pair(a: ref String, b: ref String) -> Pair {\n    return Pair { left: a, right: b }\n}\n";

/// D7 in one file: `pub` changes nothing, so `y` may take a new value while
/// `.left` is used.
#[test]
fn a_pub_struct_keeps_a_place_per_view_field() {
    let source = format!(
        "{PUB_PAIR}pub fn both() -> String {{
    let x = \"left\"
    let mut y = \"right\"
    let l = pair(x, y).left
    y = \"replaced\"
    return f\"{{l}} {{y}}\"
}}
"
    );
    let rust = lowered(&source);
    assert!(rust.contains("pub struct Pair<'a, 'a1>"), "{rust}");
    compiled("a_pub_struct_keeps_a_place_per_view_field", &source);
}

/// D7: a field whose type holds several views is one place; an enum keeps one.
#[test]
fn a_nested_view_struct_is_one_place_and_an_enum_one() {
    let source = format!(
        "{PUB_PAIR}pub struct Outer {{ pub inner: Pair, pub name: ref String }}
pub enum Either {{ Both {{ a: ref String, b: ref String }}, None }}
pub fn both() -> String {{
    let x = \"l\"
    let y = \"r\"
    let o = Outer {{ inner: pair(x, y), name: x }}
    let e = Either::Both {{ a: x, b: y }}
    let said = match e {{
        Either::Both {{ a, b }} => f\"{{a}}{{b}}\",
        Either::None => \"\",
    }}
    return f\"{{o.inner.left}} {{o.name}} {{said}}\"
}}
"
    );
    let rust = lowered(&source);
    assert!(rust.contains("pub struct Outer<'a, 'a1>"), "{rust}");
    assert!(rust.contains("pub enum Either<'a>"), "{rust}");
    compiled("a_nested_view_struct_is_one_place_and_an_enum_one", &source);
}

/// D7 across packages: the reading package takes the places from the
/// ledger's `tethered`, in order.
#[test]
fn a_pub_struct_keeps_its_places_across_packages() {
    let dir = common::scratch_dir("d7-across");
    let lib = format!("{PUB_PAIR}\nfn main() {{\n}}\n");
    let app = "use lib\n\nfn main() throws {\n    let x = \"left\"\n    let mut y = \"right\"\n    let l = lib::pair(x, y).left\n    y = \"replaced\"\n    println(l)\n    println(y)\n}\n";
    for (package, source, manifest) in [
        (
            "lib",
            lib.as_str(),
            "[package]\nname = \"lib\"\nversion = \"0.1.0\"\n",
        ),
        (
            "app",
            app,
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nlib = { path = \"../lib\" }\n",
        ),
    ] {
        std::fs::create_dir_all(dir.join(package).join("src")).expect("the package");
        std::fs::write(dir.join(package).join("nikaia.toml"), manifest).expect("a manifest");
        std::fs::write(dir.join(package).join("src/main.nika"), source).expect("a source");
    }
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_nikaia"))
        .current_dir(dir.join("app"))
        .arg("run")
        .env_remove("RUST_BACKTRACE")
        .output()
        .expect("the nikaia binary runs");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{stdout}{stderr}");
    assert_eq!(stdout, "left\nreplaced\n", "{stderr}");
    let ledger = std::fs::read_to_string(dir.join("lib/nikaia.contracts")).expect("the ledger");
    assert!(ledger.contains("\nversion = 4\n"), "{ledger}");
    assert!(
        ledger.contains("tethered = [\"left\", \"right\"]"),
        "{ledger}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
