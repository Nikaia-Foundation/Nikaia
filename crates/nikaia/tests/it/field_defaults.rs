//! **A struct's field may have a default** (ADR-331 D5, D8, #496 step 1): a
//! build-time value a literal that leaves the field out takes, evaluated once
//! where the struct is declared, recorded in the ledger, and refused with
//! `NK1234` where a literal leaves out a field that has none.
//!
//! What a literal that leaves a field out holds is in
//! `tests/language/src/types/field_defaults.nika`, run by `nikaia test`.

use crate::common;
use nikaia::testing::contracts::STD;
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn codes(source: &str) -> Vec<String> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = common::infer(&parsed);
    let library = nikaia_compiler::ledger::read(STD).expect("std ships a ledger");
    common::checked(&parsed, &own, &library)
        .findings
        .into_iter()
        .map(|f| f.code.to_text())
        .collect()
}

const PAGE: &str = "pub struct Page {\n\
     \x20   pub size: i64 = 50,\n\
     \x20   pub cursor: String?,\n\
     \x20   pub label: String = \"all = \\\"x\\\"\",\n\
     \x20   pub limit: i64? = 7,\n\
     \x20   pub step: i64 = 3 * 4,\n\
     }\n";

/// A literal that leaves out a field without a default is `NK1234`.
#[test]
fn a_field_without_a_default_may_not_be_left_out() {
    let source = format!(
        "{PAGE}\n\
         fn main() throws {{\n\
         \x20   let p = Page {{ size: 1 }}\n\
         \x20   println(f\"{{p.size}}\")\n\
         }}\n"
    );
    assert_eq!(codes(&source), vec!["NK1234".to_text()]);
}

/// A default of the wrong type is refused at the default, as a `comptime` of
/// the wrong type is (`NK1166`).
#[test]
fn a_default_of_the_wrong_type_is_refused() {
    let source = "struct Page {\n\
         \x20   size: i64 = \"x\",\n\
         \x20   label: String,\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   let p = Page { label: \"a\" }\n\
         \x20   println(f\"{p.size}\")\n\
         }\n";
    assert_eq!(codes(source), vec!["NK1166".to_text()]);
}

/// A variant is built whole: its fields take no default.
#[test]
fn a_variant_field_takes_no_default() {
    let source = "enum Shape {\n\
         \x20   Spot { x: i64 = 1 },\n\
         }\n\
         \n\
         fn main() {\n\
         }\n";
    let refused = parse_to_ast(source).expect_err("the parse refuses it");
    assert!(
        refused.to_text().contains("variant's field has no default"),
        "{refused}"
    );
}

/// D8: the ledger records each default's value after the type, and reads it
/// back, text with its quotes and a computed value as what it came to.
#[test]
fn a_default_is_recorded_in_the_ledger_and_read_back() {
    let parsed = parse_to_ast(PAGE).expect("the source parses");
    let written = nikaia_compiler::ledger_text::ledger_text(&common::infer(&parsed));
    assert!(written.contains("pub size: i64 = 50"), "{written}");
    assert!(written.contains("pub step: i64 = 12"), "{written}");
    let read = nikaia_compiler::ledger::read(&written).expect("the ledger reads back");
    assert_eq!(nikaia_compiler::ledger_text::ledger_text(&read), written);
    let page = read.types.get("Page").expect("Page is recorded");
    let label = page
        .fields
        .iter()
        .find(|f| f.name == "label")
        .expect("label");
    assert_eq!(label.default, "\"all = \\\"x\\\"\"");
}

/// **A dependency adds a defaulted field, and a consumer's literal still
/// builds** (ADR-331 D5, D8): the value crosses in the library's ledger.
#[test]
fn a_default_reaches_another_package() {
    let dir = common::scratch_dir("field-defaults-across");
    let lib = "pub struct Page {\n\
         \x20   pub cursor: String?,\n\
         \x20   pub size: i64 = 25 * 2,\n\
         }\n\
         \n\
         fn main() {\n\
         }\n";
    let app = "fn main() throws {\n\
         \x20   let p = lib::Page { cursor: null }\n\
         \x20   println(f\"{p.size}\")\n\
         }\n";
    for (package, source, manifest) in [
        (
            "lib",
            lib,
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
        .output()
        .expect("the nikaia binary runs");
    let stdout = String::from_utf8_lossy(&run.stdout).to_text();
    let stderr = String::from_utf8_lossy(&run.stderr).to_text();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(stdout, "50\n", "{stderr}");
}
