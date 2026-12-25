//! What `src/sysroot.rs` does, asked from outside it.

use nikaia::sysroot::*;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::BTreeMap;

/// #667: the key is the compiler's identity plus the files' names and
/// text; it holds no binary bytes and no checkout path.
#[test]
fn the_lowering_key_follows_text_and_compiler_not_the_binary() {
    let dir = std::env::temp_dir().join(format!("nika-key-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.nika");
    std::fs::write(&file, "fn f() -> i64 sync { 1 }\n").unwrap();
    let files = [file.clone()];
    let one = LoweredBefore::with_compiler("c1").key("m", &files);
    assert_eq!(one, LoweredBefore::with_compiler("c1").key("m", &files));
    assert_ne!(one, LoweredBefore::with_compiler("c2").key("m", &files));
    std::fs::write(&file, "fn f() -> i64 sync { 2 }\n").unwrap();
    assert_ne!(one, LoweredBefore::with_compiler("c1").key("m", &files));
    let _ = std::fs::remove_dir_all(&dir);
    // Two opens, as before and after a rebuild, name the same compiler.
    assert_eq!(
        LoweredBefore::open().compiler,
        LoweredBefore::open().compiler
    );
    assert!(!nikaia::compiler_identity().contains('/'));
}

/// #801: what a file's cache entry follows in a two-file package.
#[test]
fn the_per_file_cache_follows_the_interface() {
    let dir = std::env::temp_dir().join(format!("nika-iface-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("ifa.nika"), dir.join("ifb.nika"));
    let cache = LoweredBefore {
        root: dir.join("cache"),
        compiler: Some("iface-test".into()),
    };
    std::fs::write(
        &b,
        "fn ifb_two(mut v: Vec[String], s: String) sync { ifa_one(v, s) }\n",
    )
    .unwrap();
    let run = |a_text: &str| -> usize {
        std::fs::write(&a, a_text).unwrap();
        let mut reused = 0;
        lower_package(
            &[a.clone(), b.clone()],
            &ToolsManifest::default(),
            tools_build(),
            Some(1),
            &cache,
            &mut reused,
            true,
        )
        .unwrap();
        reused
    };
    assert_eq!(
        run("fn ifa_one(mut v: Vec[String], s: String) sync { v.push(s.clone() + \"1\") }\n"),
        0
    );
    assert_eq!(
        run("fn ifa_one(mut v: Vec[String], s: String) sync { v.push(s.clone() + \"1\") }\n"),
        2,
        "unchanged"
    );
    assert_eq!(
        run("fn ifa_one(mut v: Vec[String], s: String) sync { v.push(s.clone() + \"3\") }\n"),
        1,
        "a body change lowers A only"
    );
    assert_eq!(
        run(
            "fn ifa_one(mut v: Vec[String], s: String) sync { v.push(s.clone() + \"3\") }\nfn ifa_new() -> i64 sync { 0 }\n"
        ),
        1,
        "a function B does not name lowers A only (#1909)"
    );
    assert_eq!(
        run(
            "fn ifa_one(mut v: Vec[String], s: String) sync { v.push(s) }\nfn ifa_new() -> i64 sync { 0 }\n"
        ),
        0,
        "a change to the inferred contract lowers both"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The default sysroot is the checkout, and `std` is in it. This is the
/// in-tree flow's whole configuration.
#[test]
fn the_checkout_is_a_sysroot() {
    let sysroot = Sysroot::resolve();
    assert!(
        sysroot.std_dir().join("Cargo.toml").is_file(),
        "{} holds std",
        sysroot.root().display()
    );
}

/// D7. Two builds that differ only in their codegen table must not share a
/// compiled `std`, or switching `opt-level` would evict the other one's
/// artifacts instead of keeping its own beside them.
#[test]
fn the_codegen_table_changes_where_the_compiled_std_goes() {
    let sysroot = Sysroot::new("/nowhere");
    let plain = Codegen::new(&BTreeMap::new(), "unwind");
    let tuned = Codegen::new(
        &BTreeMap::from([("opt-level".to_text(), toml::Value::Integer(3))]),
        "unwind",
    );
    assert_ne!(
        sysroot.rlib_cache("x86_64-linux", &plain, "", ""),
        sysroot.rlib_cache("x86_64-linux", &tuned, "", ""),
    );
}

/// ADR-002 D6: the CPU level is a dimension, so two levels keep two
/// compiled `std`s, and `native` is keyed by the CPU found, which is
/// never the word or another level's name.
#[test]
fn the_cpu_level_changes_where_the_compiled_std_goes() {
    let sysroot = Sysroot::new("/nowhere");
    let codegen = Codegen::new(&BTreeMap::new(), "unwind");
    let at = |cpu: &str| sysroot.rlib_cache("x86_64-linux", &codegen, "", cpu);
    assert_ne!(at(""), at("x86-64-v3"));
    assert_ne!(at("x86-64-v2"), at("x86-64-v3"));
    if cfg!(target_arch = "x86_64") {
        let native = native_cpu("x86_64-unknown-linux-gnu").expect("rustc answers");
        assert!(
            native.starts_with("native=") && native.len() > "native=;".len(),
            "{native}"
        );
        assert_ne!(at(&native), at("x86-64-v3"));
        assert_ne!(at(&native), at("native"));
    }
}

/// ADR-002 D6: x86-64's four levels and `native`, the baseline first.
#[test]
fn x86_64_has_four_levels_and_native() {
    assert_eq!(
        cpu_levels("x86_64-unknown-linux-gnu").expect("named, no rustc asked"),
        ["x86-64", "x86-64-v2", "x86-64-v3", "x86-64-v4", "native"]
    );
}

/// The machine is a dimension; it decides what `std` can offer at all
/// (ADR-037 D1).
#[test]
fn the_machine_changes_where_the_compiled_std_goes() {
    let sysroot = Sysroot::new("/nowhere");
    let codegen = Codegen::new(&BTreeMap::new(), "unwind");
    assert_ne!(
        sysroot.rlib_cache("x86_64-linux", &codegen, "", ""),
        sysroot.rlib_cache("wasm32-unknown", &codegen, "", ""),
    );
}

/// The panic strategy is not a choice (ADR-037 D1), and it still changes the
/// code - so it is in the key beside the choices.
#[test]
fn the_panic_strategy_is_part_of_the_codegen_dimension() {
    let table = BTreeMap::new();
    assert_ne!(
        Codegen::new(&table, "unwind").render(),
        Codegen::new(&table, "abort").render(),
    );
}
