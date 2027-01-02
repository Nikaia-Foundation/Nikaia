//! **What the language means, tested in the language** (ADR-testing-v1).
//!
//! `tests/language` is a Nikaia project with a directory per topic, each a
//! package of its own (ADR-286 D37), whose `test` blocks run programs and look
//! at what they computed. `nikaia test --both-settings` builds it once per
//! setting and runs each test in a process of its own, where a test of this
//! crate used to call `rustc` and link `std` for each program on its own.
//!
//! **`src/build_time/` is a directory like the others**: a value computed while
//! the project is built is a run over the directories it reaches, not over the
//! whole project (#468, #6138).
//!
//! **In place, not in a copy**: the project keeps one path, so its builds are
//! Cargo's to reuse and a run with nothing changed compiles nothing.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::PathBuf;
use std::process::Command;

fn passes(package: &str) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests")
        .join(package);
    let out = Command::new(env!("CARGO_BIN_EXE_nikaia"))
        .args(["test", "--run-all", "--both-settings", "--project"])
        .arg(&dir)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("the nikaia binary runs");
    assert!(
        out.status.success(),
        "tests/{package} fails its own tests:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_language_package_passes_its_own_tests() {
    passes("language");
}
