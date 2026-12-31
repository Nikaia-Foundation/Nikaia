// Binaries that link `rustc_driver` need to find it at run time. Cargo does not
// add the toolchain's lib directory to the rpath, so the linked binary would
// fail to start with "librustc_driver-*.so: cannot open shared object file".
fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let sysroot = std::process::Command::new(std::env::var("RUSTC").unwrap_or("rustc".into()))
        .arg("--print=sysroot")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok());

    if let Some(sysroot) = sysroot {
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}/lib", sysroot.trim());
    }

    // The exact `rustc` cargo is building with. `tests/diagnostics.rs` compiles
    // emitted Rust with it: the crates it links against were built by this one,
    // and a different toolchain on PATH would only report that.
    println!(
        "cargo:rustc-env=NIKAIA_RUSTC={}",
        std::env::var("RUSTC").unwrap_or("rustc".into())
    );

    // The compiler's own identity for the cache key (ADR-021 D3), as a
    // fingerprint of the sources that decide the output rather than as a
    // version string. `CARGO_PKG_VERSION` stays "0.1.0" across every edit to
    // the emitter, so keying on it would leave the key still while the thing
    // it identifies moved - D7's second failure direction, where the cache
    // serves the previous emitter's output and calls it fresh. It lands only
    // on compiler developers, which is exactly why it would survive.
    println!("cargo:rustc-env=NIKAIA_COMPILER={}", compiler_fingerprint());
    println!("cargo:rustc-env=NIKAIA_SOURCES={}", sources_read());

    // The machine this compiler is built for, which is the machine it runs
    // on: the target a build without `--target` is for (`Target::host`).
    println!(
        "cargo:rustc-env=NIKAIA_HOST_TRIPLE={}",
        std::env::var("TARGET").unwrap_or_default()
    );

    // The toolchain identity that goes into the build cache key (ADR-021 D2).
    // Resolved here rather than at run time: it is the rustc that built this
    // emitter, which is the one whose output the cache would be serving, and
    // asking for it once at compile time costs no subprocess per build.
    let version = std::process::Command::new(std::env::var("RUSTC").unwrap_or("rustc".into()))
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|v| v.trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=NIKAIA_RUSTC_VERSION={version}");

    runtime_dependencies();
}

/// The two crates besides `std` that *emitted Rust* can name, as the generated
/// `Cargo.toml` will have to declare them (ADR-002 D1).
///
/// Baked in here rather than read from the workspace at run time, and that is
/// ADR-002 D4's doing. The old code walked up from `nikaia-std`'s directory to
/// find `[workspace.dependencies]`, which is true of a checkout and of nothing
/// else: a sysroot is not a Cargo workspace and has no manifest above it. The
/// versions are the *compiler's* own, because it is the compiler's emitter that
/// writes `winnow::Parser` into a program - so they travel with the compiler,
/// the same argument that keeps `std.contracts` inside this binary.
///
/// Still read rather than written down a second time: a program that linked a
/// different `winnow` from the one `winnow-grammar` was built against is a type
/// error at every `Stream` bound, so the two must not be able to drift.
fn runtime_dependencies() {
    let manifest = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace = manifest.join("../../Cargo.toml");
    println!("cargo:rerun-if-changed={}", workspace.display());

    let text = std::fs::read_to_string(&workspace).unwrap_or_else(|e| {
        panic!(
            "reading {} for the runtime's versions: {e}",
            workspace.display()
        )
    });
    let document: toml::Value =
        toml::from_str(&text).unwrap_or_else(|e| panic!("parsing {}: {e}", workspace.display()));

    for (crate_name, variable) in [
        ("winnow-grammar", "NIKAIA_RUNTIME_WINNOW_GRAMMAR"),
        ("winnow", "NIKAIA_RUNTIME_WINNOW"),
    ] {
        let value = document
            .get("workspace")
            .and_then(|w| w.get("dependencies"))
            .and_then(|d| d.get(crate_name))
            .unwrap_or_else(|| {
                panic!(
                    "{} does not declare `{crate_name}` in `[workspace.dependencies]`, \
                     and a generated program names it directly",
                    workspace.display()
                )
            });
        // One line, because a build script's output is line-oriented. Every
        // dependency value Cargo accepts renders on one line as an inline table.
        println!("cargo:rustc-env={variable}={value}");
    }
}

/// SHA256 over everything that decides what the compiler emits but the
/// lowered set (`crate::compiler_identity` adds its `LOWERED_DIGEST`): its own
/// sources and the orchestrator's, the prover's logic layer - whether a claim is proved decides
/// whether its check is emitted (ADR-contracts-v1 D3, ADR-270) - the hand Rust and
/// `.contracts` beside the compiler's half written in Nikaia, and the `std`
/// ledger `contracts::STD` bakes in with `include_str!`. Only what the binary
/// holds: the compiler's `.nika` are not in it, their lowered `.rs` are, and
/// `LOWERED_DIGEST` names those (#3288).
/// Deterministic - the files are visited in sorted order and each is hashed
/// with its path, length-prefixed so two different file sets cannot agree.
fn compiler_fingerprint() -> String {
    use sha2::{Digest, Sha256};

    let manifest = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut inputs = Vec::new();
    // This crate's own sources, but for its `.nika` and their lowering
    // (ADR-294 D23), which stand to it as the compiler's below stand to
    // `nikaia-compiler`: the lowered set names itself by its own
    // `LOWERED_DIGEST`.
    let own = manifest.join("src");
    let mut sources = Vec::new();
    collect(&own, &mut sources);
    inputs.extend(sources.into_iter().filter(|path| {
        path.extension().is_some_and(|e| e != "nika")
            && !path.starts_with(own.join("lowered"))
            && *path != own.join("lowered.rs")
    }));
    collect(&manifest.join("../nikaia-logic/src"), &mut inputs);
    // The compiler's other Rust crate: the project driver and the cache.
    collect(&manifest.join("../orchestrator/src"), &mut inputs);
    // Of the compiler's half only what is compiled into the binary, its hand
    // `.rs` and `.contracts`; neither its `.nika` (#3288: the binary holds
    // their lowered code, so an edit not yet lowered changes nothing it runs,
    // and keyed here it made the next `lower-std` miss every module) nor what
    // `lower-std` wrote from them: the lowered set names itself by
    // `LOWERED_DIGEST`, compiled into the same crate as its code (#1610),
    // `nikaia-compiler` (#3660).
    // Read here, it could be rewritten by a `lower-std` in the same checkout
    // between this script and nikaia-compiler's compile, and the binary would be
    // named after code it does not hold.
    let compiler = manifest.join("../nikaia-compiler/src");
    let mut tools = Vec::new();
    collect(&compiler, &mut tools);
    inputs.extend(tools.into_iter().filter(|path| {
        path.extension().is_some_and(|e| e != "nika")
            && !path.starts_with(compiler.join("lowered"))
            && *path != compiler.join("lowered.rs")
    }));
    inputs.push(manifest.join("../nikaia-std/std.contracts"));
    inputs.push(manifest.join("../../Cargo.lock"));
    inputs.sort();

    let mut hasher = Sha256::new();
    hasher.update(env!("CARGO_PKG_VERSION").as_bytes());
    // The rustc that builds the emitter also decides what it can emit.
    let rustc = std::process::Command::new(std::env::var("RUSTC").unwrap_or("rustc".into()))
        .arg("--version")
        .output()
        .map(|o| o.stdout)
        .unwrap_or_default();
    hasher.update((rustc.len() as u64).to_le_bytes());
    hasher.update(&rustc);
    for path in &inputs {
        println!("cargo:rerun-if-changed={}", path.display());
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let name = path
            .strip_prefix(&manifest)
            .unwrap_or(path)
            .to_string_lossy();
        hasher.update((name.len() as u64).to_le_bytes());
        hasher.update(name.as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// **The Rust and the ledgers below `crates/`, as this build reads them**
/// (ADR-prover-loops-v1 D19, #4715): SHA-256 over a line per file, its path and
/// the SHA-256 of its bytes. `walker_digest.nika` reads the same files the same
/// way when `lower-std` runs, and names the walker only where the two agree.
/// Every lowered file counts here, unlike in [`compiler_fingerprint`]; one
/// rewritten between this script and the compile is caught there, by the
/// index's `LOWERED_DIGEST`.
fn sources_read() -> String {
    use sha2::{Digest, Sha256};

    let crates = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let mut files = Vec::new();
    collect(&crates, &mut files);
    let mut lines: Vec<String> = files
        .iter()
        .filter(|path| path.extension().is_some_and(|e| e != "nika"))
        .filter_map(|path| {
            let name = path.strip_prefix(&crates).ok()?.to_str()?.to_string();
            let left_out = ["target", "tests", "benches", "examples"];
            if name
                .split('/')
                .rev()
                .skip(1)
                .any(|dir| left_out.contains(&dir))
            {
                return None;
            }
            println!("cargo:rerun-if-changed={}", path.display());
            Some(format!(
                "{name} {:x}\n",
                Sha256::digest(std::fs::read(path).ok()?)
            ))
        })
        .collect();
    lines.sort();
    format!("{:x}", Sha256::digest(lines.concat()))
}

fn collect(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e == "rs" || e == "nika" || e == "contracts")
        {
            out.push(path);
        }
    }
}
