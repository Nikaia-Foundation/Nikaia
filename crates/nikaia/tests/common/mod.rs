//! Compiling emitted Rust from inside a test.
//!
//! A generated program links `nikaia_std`, `winnow_grammar` and `winnow`, and
//! all three are in cargo's deps directory - along with other copies of them:
//! the build-dependency graph builds the parser backend a second time under a
//! different Cargo profile, and an earlier build may have left a stale hash behind.
//! Two copies of `winnow` in one program is a type error at every `Stream`
//! bound, so guessing by modification time is not good enough.
//!
//! The copies that belong together are named in the crate metadata: an rlib
//! lists its dependencies as `name-hash`, and the hash is the one in the
//! file name. So one anchor - the newest `nikaia_std`, of which a build has
//! exactly one - and the rest is read, not guessed.
//!
//! **Read with nothing unstable.** A dependency's `extra-filename` is a plain
//! string *inside* the metadata, so the question is answered by asking it the
//! other way round rather than by asking the compiler to list anything: of the
//! candidate rlibs on disk, which one's filename hash appears in the anchor's
//! bytes. Exactly one may, and the helper refuses to guess if that is not so.

#![allow(dead_code)]
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The `rustc` cargo built this test with. `build.rs` hands it over: the crates
/// in the deps directory were built by it, and any other toolchain on PATH
/// would only report that.
pub fn rustc() -> &'static str {
    env!("NIKAIA_RUSTC")
}

/// **The profile directory this test was built in** (`target/release`):
/// the test binary's `deps/` is in it under Cargo's older layout, its
/// `build/nikaia/<hash>/out/` under the layout Cargo 1.100 always uses
/// (#2136).
pub fn profile_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    let parent = exe.parent().expect("the test binary's directory");
    if parent.file_name().is_some_and(|name| name == "deps") {
        return parent
            .parent()
            .expect("the profile directory")
            .to_path_buf();
    }
    exe.ancestors()
        .nth(5)
        .expect("the profile directory above build/<crate>/<hash>/out")
        .to_path_buf()
}

/// The directories this test's crates were built in.
pub fn deps_dirs() -> &'static [PathBuf] {
    static DIRS: std::sync::OnceLock<Vec<PathBuf>> = std::sync::OnceLock::new();
    DIRS.get_or_init(|| dependency_dirs(&profile_dir()))
}

/// **Where Cargo put the crates of a profile directory**: its `deps/`
/// (Cargo's older layout) and each crate's `build/<crate>/<hash>/out/` (the
/// layout Cargo 1.100 always uses, #2136).
pub fn dependency_dirs(profile: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if profile.join("deps").is_dir() {
        dirs.push(profile.join("deps"));
    }
    let crates = std::fs::read_dir(profile.join("build"))
        .into_iter()
        .flatten();
    for unit in crates
        .flatten()
        .flat_map(|krate| std::fs::read_dir(krate.path()).into_iter().flatten())
    {
        let out = unit.ok().map(|unit| unit.path().join("out"));
        if let Some(out) = out.filter(|out| out.is_dir()) {
            dirs.push(out);
        }
    }
    dirs.sort();
    dirs
}

/// The directories searched, as a message names them.
fn shown_dirs() -> String {
    profile_dir().display().to_text()
}

/// The newest rlib of a crate. Used for the anchor only.
fn newest_rlib(crate_name: &str) -> PathBuf {
    let mut found = candidates(crate_name);
    found.sort_by_key(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok());
    found
        .pop()
        .unwrap_or_else(|| panic!("no {crate_name} rlib in {}", shown_dirs()))
}

/// Every `lib<crate_name>-<hash>.rlib` in the deps directories.
fn candidates(crate_name: &str) -> Vec<PathBuf> {
    rlibs_in(deps_dirs(), crate_name)
}

/// Every `lib<crate_name>-<hash>.rlib` in `dirs`.
pub fn rlibs_in(dirs: &[PathBuf], crate_name: &str) -> Vec<PathBuf> {
    let prefix = format!("lib{crate_name}-");
    let mut found: Vec<_> = dirs
        .iter()
        .flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten())
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            name.starts_with(&*prefix) && name.ends_with(".rlib")
        })
        .collect();
    found.sort();
    found
}

/// The rlib `of` was built against for `crate_name`, from `of`'s own metadata.
///
/// An rlib's metadata records each direct dependency's `extra-filename` - the
/// `-<hash>` in its file name - as a plain string, so the one copy `of` links
/// is the one candidate whose hash occurs in `of`'s bytes. One match is the
/// answer; none or several is a deps directory this helper must not guess at.
fn dependency_of(of: &Path, crate_name: &str) -> PathBuf {
    let bytes = std::fs::read(of).unwrap_or_else(|e| panic!("read {}: {e}", of.display()));
    let candidates = candidates(crate_name);

    let mut matched: Vec<&PathBuf> = Vec::new();
    for candidate in &candidates {
        let name = candidate
            .file_name()
            .and_then(|n| n.to_str())
            .expect("rlib file name");
        let hash = name
            .trim_start_matches(&*format!("lib{crate_name}"))
            .trim_end_matches(".rlib");
        if contains(&bytes, hash.as_bytes()) {
            matched.push(candidate);
        }
    }

    match matched.as_slice() {
        [one] => (*one).clone(),
        _ => panic!(
            "{} names {} of the {} `{crate_name}` rlibs in {}: {:?}",
            of.display(),
            matched.len(),
            candidates.len(),
            shown_dirs(),
            candidates
                .iter()
                .map(|p| p.file_name().expect("file name"))
                .collect::<Vec<_>>()
        ),
    }
}

/// `haystack.contains(needle)` for bytes. An rlib is megabytes, so this looks
/// for the needle's first byte rather than comparing at every offset.
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    let Some((first, rest)) = needle.split_first() else {
        return true;
    };
    let mut from = 0;
    while let Some(offset) = haystack[from..].iter().position(|byte| byte == first) {
        let at = from + offset + 1;
        match haystack.get(at..at + rest.len()) {
            Some(window) if window == rest => return true,
            Some(_) => from = at,
            None => return false,
        }
    }
    false
}

/// The `--extern` arguments for a generated program: one consistent set.
pub fn externs() -> Vec<String> {
    let std = newest_rlib("nikaia_std");
    let grammar = dependency_of(&std, "winnow_grammar");
    let winnow = dependency_of(&grammar, "winnow");

    vec![
        format!("nikaia_std={}", std.display()),
        format!("winnow_grammar={}", grammar.display()),
        format!("winnow={}", winnow.display()),
    ]
    .into_iter()
    .flat_map(|e| ["--extern".to_text(), e])
    .collect()
}

/// **The programs a corpus sweep reads in `dir`**: every `.nika` directly in
/// it, and the one file of each package there whose `src/` holds one
/// ([ADR-testing-v1](../../../../docs/specification/adr/adr-testing-v1.md) D4 moved most of
/// `examples/` into packages of a file each, with their output tests beside
/// them). A package of several files is not a standalone program - one of
/// its files names types another declares - and is left to the test that
/// builds it. Sorted, so what a sweep covers does not depend on `readdir`.
#[allow(dead_code)]
pub fn standalone_programs(dir: &Path) -> Vec<PathBuf> {
    let nika = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().is_some_and(|e| e == "nika"))
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut found = nika(dir);
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if let [only] = nika(&entry.path().join("src")).as_slice() {
            found.push(only.clone());
        }
    }
    found.sort();
    found
}

/// **The trust a corpus program is built with** (ADR-trust-v1 D1-D3): its
/// manifest's `[trust]`, as the manifest reader writes it (`args`, `files`,
/// `files:DIR`). `examples/1brc.nika` is a file of its own with no manifest:
/// the harnesses that build it (`benches/brc/brc.nika`, `benches/perf.baseline`)
/// write the `[trust]` its header names, `args` and `files`.
#[allow(dead_code)]
pub fn corpus_trust(path: &Path) -> Vec<String> {
    if path.ends_with("examples/1brc.nika") {
        return vec!["args".to_text(), "files".to_text()];
    }
    nikaia::testing::manifest::Manifest::find(path)
        .map(|manifest| manifest.file().trust.clone())
        .unwrap_or_default()
}

/// **`library` with the program's `[trust]` applied** (ADR-trust-v1 D1), as
/// the build's std ledger has it: each source a key names carries the key,
/// so a path read from a trusted `cli::args` is no `NK1308`.
#[allow(dead_code)]
pub fn trusted_library(
    path: &Path,
    library: &nikaia::testing::contracts::Ledger,
) -> nikaia::testing::contracts::Ledger {
    let mut ledger = library.clone();
    let trust = corpus_trust(path);
    if !trust.is_empty() {
        nikaia_compiler::trust::trust_sources(&mut ledger, &trust);
    }
    ledger
}

/// **What a corpus sweep finds in one of [`standalone_programs`], checked as
/// `nikaia build` checks it** (#679): a file whose project declares Nikaia
/// packages is checked against the program's ledger, with those packages'
/// contracts in it and their names as modules, as the build does
/// (`project::lower_reading`). Alone it would meet `http::listen` as an unknown
/// callee, which keeps what it is handed (ADR-views-v5 D2 fails closed), and refuse
/// a lambda's `serve(at)` the build accepts. Every other file is checked alone.
///
/// **With a build-time directory, as the build has one** (ADR-321 D19, #1530): an option
/// default such as `packages/http`'s `head_timeout: time::Duration =
/// 10.seconds()` is computed by compiling it, and a check handed no place to
/// compile refuses it with `NK1127` although `nikaia build` accepts it.
///
/// **With the program's `[trust]`** ([`trusted_library`]), as the build
/// reads it (ADR-trust-v1 D1).
#[allow(dead_code)]
pub fn corpus_findings(
    path: &Path,
    parsed: &nikaia::testing::parser::Parsed,
    library: &nikaia::testing::contracts::Ledger,
) -> Vec<nikaia::testing::check::Finding> {
    let library = &trusted_library(path, library);
    let build_time_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("corpus-build-time");
    let root = path.parent().unwrap_or(Path::new("."));
    let reads = nikaia::testing::assets::Reads::at(root).building_in(build_time_dir);
    // **A file of `std`'s own source is checked as `std` is** (`@twin_of` is
    // its own, ADR-text-representation-v2 D43; its helpers, #1606).
    // So is the parser generator's runtime, a module of `std` (#3931).
    let has = |name: &str| path.components().any(|c| c.as_os_str() == name);
    let within_std = has("nikaia-std") && has("src") || has("parser-generator") && has("runtime");
    let checked = |own: &nikaia::testing::contracts::Ledger, modules: &BTreeSet<String>| {
        let mut checked = nikaia::testing::check::check_against(
            parsed,
            &[],
            own,
            library,
            modules,
            &nikaia::testing::check::Newly::new(),
            &reads,
        );
        if within_std {
            // `std` reaches its own helpers (#1606) at the default
            // `raw-sinks` (ADR-raw-sinks-1 D3).
            checked.findings = nikaia_compiler::check_access::check_access_inside_std(
                &checked.findings,
                &checked.facts.std_helpers_reached,
            );
            checked.findings =
                nikaia_compiler::project_check::project_check_raw_sinks_in_std(&checked.findings);
        }
        checked.findings
    };
    if let Ok((program, packages)) = nikaia::testing::project::read_file(path)
        && !packages.is_empty()
    {
        let own = program.contracts_as_promised();
        let modules = program.package_names();
        return checked(&own, &modules);
    }
    let own = nikaia::contracts::infer(parsed);
    checked(&own, &BTreeSet::new())
}

/// Runs `command` at a `user-pool` setting (ADR-threads-v3 D2): `"1"` points
/// `NIKAIA_RUNTIME_CONFIG` at a file saying `user-pool = 1`, so every task
/// runs on the program's own thread (D6); any other setting leaves the
/// runtime configuration unset, which is the default pool.
pub fn at_pool<'c>(command: &'c mut Command, setting: &str) -> &'c mut Command {
    static ONE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if setting == "1" {
        let path = ONE.get_or_init(|| {
            let path = run_root().join("user-pool-1.toml");
            std::fs::write(&path, "user-pool = 1\n").expect("the runtime configuration");
            path
        });
        command.env("NIKAIA_RUNTIME_CONFIG", path)
    } else {
        command.env_remove("NIKAIA_RUNTIME_CONFIG")
    }
}

/// A scratch directory of this test's own. The tests run in parallel threads
/// of one process, and two of them sharing a file name means one compiles the
/// other's code.
///
/// Inside [`run_root`], never directly in the temp directory: every test ends
/// by removing the directory it was handed, and it removes a path it *computed*
/// rather than one it was given a handle to. While the name was
/// `nikaia-<purpose>-<pid>-<n>` in the shared temp directory, the only thing
/// keeping one run off another run's path was the process id - and `pid_max` is
/// 32768 here, so a long-lived checkout gets the same id back. Under a root
/// that no other run can name, the computed path cannot belong to anybody else.
pub fn scratch_dir(purpose: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = run_root().join(format!("{purpose}-{id}"));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

/// The one directory this test binary owns, made once and named so that no
/// other run can arrive at the name.
///
/// The process id alone is not enough (it comes back around), so the name
/// carries the time the root was made as well. Two binaries of the same run
/// start in the same nanosecond about as often as they get the same pid, and
/// they cannot do both at once: the pair is what makes the name unique, not
/// either half.
///
/// **Under `target/`, not under the temp directory.** Something outside these
/// tests removes `/tmp/nikaia-*` wholesale when the disk fills: 340 directories
/// were listed and, seconds later, the same glob matched nothing. A run-scoped
/// name does not survive that - `nikaia-run-…` matches `nikaia-*` too - so the
/// tree lives beside the rlibs the tests already read instead. That directory
/// belongs to this checkout (a second worktree has its own), nothing sweeps it
/// from outside, and `cargo clean` collects it with everything else.
fn run_root() -> &'static Path {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let scratch = profile_dir().join("nikaia-scratch");
        sweep_stale_scratch_dirs(&scratch);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|since| since.as_nanos())
            .unwrap_or(0);
        let root = scratch.join(format!("{}-{stamp:x}", std::process::id()));
        std::fs::create_dir_all(&root).expect("scratch root");
        root
    })
}

/// Remove scratch directories a previous run left behind.
///
/// A directory is kept after the test that made it, deliberately: a failure is
/// much easier to look at with the emitted Rust and the binary still on disk.
/// Nothing removed them afterwards, so they accumulated - a run of the suite
/// leaves dozens, and they were found 891 deep and 2.1 GB heavy, with the
/// filesystem full.
///
/// **A root whose run has ended is collected at once, and the clock is only the
/// fallback.** Thirteen tests across four files create a scratch directory and
/// never remove it - `ordering`'s are 14 MB each, because they hold a compiled
/// binary - so "every test cleans up after itself" is a rule this suite has
/// already broken four times and will break again. What is reliable is that a
/// root belongs to a process, and a process either exists or does not: 578 roots
/// and 4.2 GB had built up inside one session before this asked.
///
/// So a root goes when **its process is gone**. That is exact rather than
/// cautious: a concurrent run's root is protected because its process is alive,
/// not because an hour has not passed. The clock stays for the one case liveness
/// cannot answer - a root whose process id has been handed to somebody else
/// since - and six hours rather than minutes because being wrong in that
/// direction deletes a running build's files.
///
/// Once per process, and before the root exists rather than on every
/// [`scratch_dir`] call, because a `readdir` is not free and the answer cannot
/// change usefully within one run.
///
/// `within` is the scratch tree and nothing else, so the sweep can only reach
/// roots of runs of this checkout. That is the difference from what this did
/// while the directories were loose in the temp directory: there, a prefix was
/// all that stood between the sweep and somebody else's files.
fn sweep_stale_scratch_dirs(within: &Path) {
    let Ok(entries) = std::fs::read_dir(within) else {
        // First run in a fresh `target/`: there is nothing to sweep.
        return;
    };
    let cutoff = std::time::Duration::from_secs(6 * 60 * 60);
    for entry in entries.flatten() {
        let name = entry.file_name();
        let stale = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .and_then(|at| at.elapsed().map_err(std::io::Error::other))
            .is_ok_and(|age| age > cutoff);
        if stale || run_has_ended(&name.to_string_lossy()) {
            // Best effort: another run may be removing the same directory, and
            // losing that race is not this run's problem.
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Whether the run that made a root named `<pid>-<stamp>` is over.
///
/// **Every uncertainty answers "still running"**, which is the direction that
/// keeps a live build's files: a name this does not recognise, a system with no
/// `/proc` to ask, and this run's own root all come back `false`. The cost of
/// being wrong here is deleting files a test is using; the cost of being wrong
/// the other way is a directory that waits six hours.
fn run_has_ended(root: &str) -> bool {
    if !Path::new("/proc").is_dir() {
        return false;
    }
    let Some(pid) = root.split('-').next().and_then(|p| p.parse::<u32>().ok()) else {
        return false;
    };
    if pid == std::process::id() {
        return false;
    }
    !Path::new(&format!("/proc/{pid}")).exists()
}

/// `-L dependency=<dir>` for each of `dirs`.
pub fn dependency_args(dirs: &[PathBuf]) -> Vec<String> {
    dirs.iter()
        .flat_map(|dir| ["-L".to_text(), format!("dependency={}", dir.display())])
        .collect()
}

/// Compile emitted Rust. `args` are rustc's, after the edition and the externs
/// - `--crate-type`, `--emit`, `-O`, `--error-format`, `-o`.
pub fn compile(source: &Path, args: &[&str]) -> Output {
    Command::new(rustc())
        .args(["--edition", "2024"])
        .args(dependency_args(deps_dirs()))
        .args(externs())
        .args(args)
        .arg(source)
        .output()
        .expect("run rustc")
}

/// The official package `packages/html`, compiled into `dir` as the crate a
/// `dsl html` template's program links (ADR-338 D2): what `--extern html=` is
/// given.
pub fn html_crate(dir: &Path) -> PathBuf {
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/html/src/main.nika");
    let source = std::fs::read_to_string(&package).expect("packages/html");
    let parsed = nikaia::testing::parser::parse_to_ast(&source).expect("packages/html parses");
    let lowered = nikaia::testing::emit::emit_program(&parsed, Default::default())
        .expect("packages/html lowers")
        .rust;
    let rust = dir.join("html.rs");
    std::fs::write(&rust, lowered).expect("write the Rust");
    let built = dir.join("libhtml.rlib");
    let compiled = compile(
        &rust,
        &[
            "--crate-type",
            "rlib",
            "--crate-name",
            "html",
            "-O",
            "-o",
            built.to_str().expect("utf-8 path"),
        ],
    );
    assert!(
        compiled.status.success(),
        "packages/html did not compile:\n{}",
        std::string::String::from_utf8_lossy(&compiled.stderr)
    );
    built
}

/// **The method this repository uses to mean "no ledger describes this"**, and
/// the one place to change it.
///
/// A test about an unresolved call needs a name nothing has written down — and
/// every real `std` name is a *candidate* for being written down, so such a test
/// breaks the day the ledger does its job. That has now happened four times
/// here: `String::push_str`, `cli::args().nth`, and `String::to_uppercase`
/// twice. Each time the fix was the same edit in a different file, found by a
/// red test rather than by looking.
///
/// So the name lives here. **When somebody writes this one down**, they will
/// break the tests that use it — which is correct, and the fix is one line:
/// point this at another method `std.contracts` does not carry, and check that
/// it still is one. What those tests measure is the *rule* that an unresolved
/// call says nothing; which name is unresolved is an accident of the day.
///
/// The better fixture would have been an absence the **language** decides rather
/// than one the ledger merely has not filled —
/// [ADR-024](../../../../docs/specification/adr/adr-024.md) D4's erased generic.
/// That road is closed rather than waiting:
/// [ADR-295](../../../../docs/specification/adr/adr-295.md) D5 made a member on
/// a parameter with no bound `NK1126`, so the erasure is now a **refusal** and
/// not an unknown. This constant stays, and the day somebody writes
/// `split_off` down it moves rather than goes (it was `insert_str` until that
/// was written down, #1180).
pub const UNDESCRIBED_METHOD: &str = "split_off";

/// The same, as a call on a `String` receiver: `s.split_off(0, "x")`.
pub fn undescribed_call(receiver: &str) -> String {
    format!("{receiver}.{UNDESCRIBED_METHOD}(0, \"x\")")
}

/// An undescribed method that **hands back a `String`**, for a test that needs
/// a *value* the checker cannot type rather than a statement it cannot type.
///
/// `insert_str` above yields nothing, so it cannot stand where a value is
/// wanted. `to_ascii_uppercase` is in neither `String`'s entries nor `str`'s,
/// so a call on a `String` receiver is `?` and still compiles, which is what a
/// test that lowers *and* runs needs.
///
/// **Here rather than written into a test**, for the reason the constant above
/// is: five tests have broken on a name somebody wrote down, and the fifth was
/// `.clone()` — `nullable.rs` used `self.name.clone()` as its example of a value
/// nothing could type, and
/// [ADR-083](../../../../docs/specification/adr/adr-083.md) put `String::clone`
/// in the ledger because `NK1131`'s advice needed it. That is the ledger getting
/// better and a test measuring the wrong thing, which is exactly the pair this
/// file exists to keep apart. The sixth was `repeat`: it was `str`'s only, until
/// [ADR-text-representation-v2](../../../../docs/specification/adr/adr-text-representation-v2.md) D18 let a `String`
/// receiver find `str`'s entries.
pub const UNDESCRIBED_VALUE_METHOD: &str = "to_ascii_uppercase";

/// `s.to_ascii_uppercase()` — an undescribed call that yields a `String`.
pub fn undescribed_value(receiver: &str) -> String {
    format!("{receiver}.{UNDESCRIBED_VALUE_METHOD}()")
}

// --- build-time code ----------------------------------------------------------

/// **One build-time directory for every test**, as a build keeps one beside its cache: a
/// `comptime` or a default that calls something is compiled and run there
/// ([ADR-321](../../../docs/specification/adr/adr-321.md) D1), and the library
/// it links against is built once.
pub fn build_time_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("comptime-compiled")
}

/// What a build may read, with the build-time directory it builds in.
pub fn reads() -> nikaia::testing::assets::Reads {
    nikaia::testing::assets::Reads::at(build_time_dir()).building_in(build_time_dir())
}

/// The ledger as a build infers it, its defaults compiled in the build-time directory.
pub fn infer(parsed: &nikaia::testing::parser::Parsed) -> nikaia::testing::contracts::Ledger {
    nikaia::testing::comptime_run::defaults_compiled_in(Some(&build_time_dir()), || {
        nikaia::contracts::infer(parsed)
    })
}

/// The check a build runs, with the build-time directory.
pub fn checked(
    parsed: &nikaia::testing::parser::Parsed,
    own: &nikaia::testing::contracts::Ledger,
    library: &nikaia::testing::contracts::Ledger,
) -> nikaia::testing::check::Checked {
    nikaia::testing::check::check_against(
        parsed,
        &[],
        own,
        library,
        &std::collections::BTreeSet::new(),
        &nikaia::testing::check::Newly::new(),
        &reads(),
    )
}

/// **`work` over `items` on every core**, the results in the order of the
/// items (CI speed, 2026-11-14): a test that checks every program of the
/// repository one after another took minutes on one thread of four.
pub fn in_parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.min(items.len().max(1)))
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(at) else {
                            break;
                        };
                        mine.push((at, work(item)));
                    }
                    mine
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a worker thread"))
            .collect()
    });
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, result)| result).collect()
}
