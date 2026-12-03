//! The build switches come from `nikaia.toml`, and a flag overrides them
//! (ADR-037 D5).
//!
//! `manifest.rs`'s own unit tests hold the precedence rule. What is checked
//! here is the half those cannot see: that the resolved value actually reaches
//! the emitter, so a committed key is a property of the project and not a
//! comment in a file nothing reads. How many threads run the program's code is
//! no key of it: `user-pool`, where the program runs (ADR-threads-v1 D1, D2).
//!
//! **There are two switches again** ([ADR-292](../../../docs/specification/adr/adr-292.md)
//! D7): `ordering` went with the reordering it turned off, and Part I 1.2's
//! *"there are exactly two things to choose"* is true once more, having been
//! three.

use crate::common;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::{Path, PathBuf};
use std::process::Command;

/// What the emitted Rust says on a target with threads (ADR-threads-v1 D1).
///
/// [ADR-303](../../../docs/specification/adr/adr-303.md) D4: the generated
/// `fn main` starts the runtime and tells it what this build allows, one word
/// in one line of the output.
///
/// It used to be the presence of an overlapped pair, which stopped being a
/// marker when [ADR-292](../../../docs/specification/adr/adr-292.md) D1
/// withdrew the reordering.
const AT_YES: &str = "UserCode::Concurrent";

/// A project directory: a manifest, and a source plain enough that what the
/// emitted Rust differs by is the switch and nothing else.
fn project(purpose: &str, manifest: &str) -> PathBuf {
    let dir = common::scratch_dir(purpose);
    std::fs::write(
        dir.join("nikaia.toml"),
        format!("[package]\nname = \"switches\"\nversion = \"0.1.0\"\n\n{manifest}"),
    )
    .expect("the manifest");
    std::fs::write(
        dir.join("main.nika"),
        "use std::fs\n\
         fn main() throws {\n\
         \x20   fs::write(\"eins.txt\", fs::Root::Anywhere, \"a\") catch { }\n\
         \x20   fs::write(\"zwei.txt\", fs::Root::Anywhere, \"bb\") catch { }\n\
         \x20   println(\"fertig\")\n\
         }",
    )
    .expect("the source");
    dir
}

/// Lower the project and hand back the emitted Rust.
fn lower(dir: &Path, flags: &[&str]) -> String {
    let output = dir.join("out.rs");
    let run = Command::new(env!("CARGO_BIN_EXE_nikaia"))
        .args(["lower", dir.join("main.nika").to_str().unwrap()])
        .args(["--output", output.to_str().unwrap()])
        .args(["--no-cache"])
        .args(flags)
        .output()
        .expect("the nikaia binary runs");
    assert!(
        run.status.success(),
        "lowering failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    String::from(std::fs::read_to_string(&output).expect("the emitted Rust"))
}

/// One build for every pool: a project with no `[build]` table can start the
/// pool, whose size the runtime configuration sets (ADR-threads-v1 D1, D2).
#[test]
fn the_default_build_can_start_the_pool() {
    let plain = project("manifest-absent", "");
    assert!(
        lower(&plain, &[]).contains(AT_YES),
        "a project with no `[build]` table must be able to start the pool"
    );
}

/// A switch misspelled in the manifest must fail the build, not be ignored.
///
/// The trap it closes: the manifest spells it `reentrancy-check`, so an
/// underscore is the mistake a person actually makes - and a silently ignored
/// key would leave the build at a default the author believed they had changed.
#[test]
fn a_misspelled_key_fails_the_build_and_names_itself() {
    let dir = project("manifest-typo", "[build]\nreentrancy_check = \"no\"\n");
    let run = Command::new(env!("CARGO_BIN_EXE_nikaia"))
        .args(["lower", dir.join("main.nika").to_str().unwrap()])
        .output()
        .expect("the nikaia binary runs");

    assert!(!run.status.success(), "an unknown `[build]` key must fail");
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        stderr.contains("reentrancy_check") && stderr.contains("nikaia.toml"),
        "the refusal must name the key and the file: {stderr}"
    );
}
