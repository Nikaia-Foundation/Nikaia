//! What `src/manifest.rs` does, asked from outside it.

use nikaia::manifest::{Dependency, Manifest};
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

// The other tests of this module moved to `tools/manifest.nika` (ADR-294,
// #125). These read `toml::Value`s, a flag, or a tuple with a nullable slot
// that a list literal cannot yet lower.

#[test]
fn a_flag_beats_the_manifest_and_the_manifest_beats_the_default() {
    let manifest = Manifest::parse("[build]\ntarget = \"wasm32-unknown\"\n").expect("parses");
    assert_eq!(
        manifest.setting("target", None, "x86_64-linux"),
        "wasm32-unknown"
    );
    assert_eq!(
        manifest.setting("target", Some("x86_64-linux"), "x86_64-linux"),
        "x86_64-linux"
    );
    assert_eq!(
        manifest.setting("ordering", None, "effects"),
        "effects",
        "a key the manifest does not carry falls through to the default"
    );
}

/// Part III 13.3's two shapes. `type = "rust"` says crates.io, and the
/// marker is Nikaia's - Cargo would refuse it as an unknown key, so it does
/// not travel (ADR-002 D1).
#[test]
fn a_rust_dependency_passes_through_without_its_marker() {
    let manifest = Manifest::parse(
        "[dependencies]\nhttp_server = \"1.2\"\nregex = { type = \"rust\", version = \"1.5\" }\n",
    )
    .expect("parses");

    match &manifest.dependencies()["regex"] {
        Dependency::Rust(value) => {
            assert_eq!(
                value.get("version").and_then(toml::Value::as_str),
                Some("1.5")
            );
            assert!(
                value.get("type").is_none(),
                "the marker does not reach Cargo"
            );
        }
        other => panic!("regex is a Rust crate, not {other:?}"),
    }
    // ADR-286 D24: a version is Cargo's renaming to `nikaia_<key>`.
    match &manifest.dependencies()["http_server"] {
        Dependency::Nikaia(value) => assert_eq!(
            value.get("package").and_then(toml::Value::as_str),
            Some("nikaia_http_server")
        ),
        other => panic!("http_server is a package by version, not {other:?}"),
    }
}
