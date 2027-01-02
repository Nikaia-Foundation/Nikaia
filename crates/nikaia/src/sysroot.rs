//! The sysroot: where a generated project finds `nikaia-std`, and where the
//! compiled `std` is kept.
//!
//! [ADR-002](../../../docs/specification/adr/adr-002.md) D4. `nikaia-std` is
//! not published, so a generated project cannot reach it through a registry. It
//! reaches it through a **sysroot** - a directory that travels with the
//! compiler and holds `std`'s *sources*, with the Nikaia half already lowered to
//! Rust. Nothing needs the compiler to build `std`, which is the whole of why
//! the 58 packages that used to exist only to build it are gone.
//!
//! Two things live here:
//!
//! * **Where `std` is.** [`Sysroot::resolve`] - `NIKAIA_SYSROOT`, or the
//!   checkout this compiler was built from, which is what makes a build inside
//!   the repository work with no configuration at all.
//! * **Where the compiled `std` is.** [`Sysroot::rlib_cache`] - a directory in
//!   the user's cache named by [`Key::sysroot`], so a second project on the
//!   same machine links what the first one built instead of compiling it again.
//!
//! The **ledger** is not one of them. `std.contracts` is baked into this binary
//! with `include_str!` ([`crate::build_state::STD`]) and is read from there, never
//! from the sysroot. [ADR-005](../../../docs/specification/adr/adr-005.md) D8
//! says ledger stability across toolchain versions is explicitly *not*
//! required, so a `std` that could be paired with a different compiler would let
//! the ledger describe a compiler that is not there. Keeping the copy the
//! compiler answers from inside the compiler makes that pairing impossible
//! rather than merely discouraged.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use nikaia_compiler::sysroot_cache;
use nikaia_std::rt::exec::block_on;
use orchestrator::cache::{self, Key, Layout};

/// The development override, named for what it is.
///
/// It replaced `NIKAIA_STD_PATH`, which named a *crate directory* and could
/// therefore only ever answer one of the questions this module answers.
pub const SYSROOT_VAR: &str = "NIKAIA_SYSROOT";

/// **The toolchain's Nikaia is one package** (ADR-294): every `.nika` in
/// `crates/nikaia-compiler/src` shares one namespace, as the files of a package do (Part I 9.1,
/// ADR-286 D1), and is lowered into this one file beside them. A name declared
/// in any of them is written as it is in any other, and a helper exists once.
const TOOLS_PACKAGE: &str = "lowered.rs";

/// The directory beside [`TOOLS_PACKAGE`] that holds one generated file per
/// `.nika` (#667 step 4): each is a Rust module of its own, so a change to
/// one `.nika` recompiles one module.
const TOOLS_FILES: &str = "lowered";

/// **A toolchain package's manifest** (#1976): a `nikaia.toml` beside its
/// files, read as every project's is, which says what the package is: its
/// dependencies (#1163), whether it is `within = "std"`, and the ledger of
/// described names it is checked against (ADR-294 D9.3).
const TOOLS_MANIFEST: &str = "nikaia.toml";

/// A sysroot: a directory with `nikaia-std/` in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sysroot {
    root: PathBuf,
}

impl Sysroot {
    /// `NIKAIA_SYSROOT`, or the checkout this compiler was built from.
    ///
    /// The default is `crates/` - the directory `nikaia-std` sits in - which is
    /// what makes `cargo test --workspace` and a build inside the repository
    /// work with nothing set. An installed compiler points the variable at its
    /// own `nikaia-std`'s parent.
    pub fn resolve() -> Sysroot {
        let root = match std::env::var_os(SYSROOT_VAR) {
            Some(dir) => PathBuf::from(dir),
            None => {
                let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
                here.canonicalize().unwrap_or(here)
            }
        };
        Sysroot { root }
    }

    pub fn new(root: impl Into<PathBuf>) -> Sysroot {
        Sysroot { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The official packages the toolchain ships, one directory each under
    /// its name ([ADR-338](../../docs/specification/adr/adr-338.md) D2, Part
    /// III 17.3): `packages/` beside the sysroot, as in the repository.
    pub fn packages_dir(&self) -> PathBuf {
        let dir = self.root.join("..").join("packages");
        dir.canonicalize().unwrap_or(dir)
    }

    /// The `nikaia-std` a generated project depends on by path.
    pub fn std_dir(&self) -> PathBuf {
        sysroot_cache::sysroot_std_dir(&self.root)
    }

    /// `std`'s Nikaia half, sorted (`sysroot_std_modules`).
    pub fn std_modules(&self) -> Result<Vec<PathBuf>> {
        listed(sysroot_cache::sysroot_std_modules(&self.root), || {
            let src = self.std_dir().join("src");
            format!("reading {} for std's Nikaia modules", src.display())
        })
    }

    /// The directory of the toolchain's Nikaia package (`sysroot_tools_dir`).
    pub fn tools_dir(&self) -> PathBuf {
        sysroot_cache::sysroot_tools_dir(&self.root)
    }

    /// The directory of `std`'s run-time Nikaia package (#723): unpublished
    /// like the tools, but compiled into every program.
    pub fn runtime_dir(&self) -> PathBuf {
        sysroot_cache::sysroot_runtime_dir(&self.root)
    }

    /// The toolchain's packages `lower-std` lowers (`sysroot_toolchain_packages`):
    /// the compiler's, the run-time one, the parser runtime (#3931) and
    /// `crates/nikaia`'s (ADR-294 D23).
    pub fn toolchain_packages(&self) -> Vec<PathBuf> {
        sysroot_cache::sysroot_toolchain_packages(&self.root)
    }

    /// The toolchain's Nikaia modules, sorted (`sysroot_tool_modules`).
    pub fn tool_modules(&self) -> Result<Vec<PathBuf>> {
        listed(sysroot_cache::sysroot_tool_modules(&self.root), || {
            let dir = self.tools_dir();
            format!(
                "reading {} for the toolchain's Nikaia modules",
                dir.display()
            )
        })
    }

    /// Where the compiled `std` for this build goes (ADR-002 D4).
    ///
    /// A directory in the user's cache named by [`Key::sysroot`]. It is a Cargo
    /// target directory and Cargo's own fingerprinting owns what is stale
    /// *inside* it ([ADR-021](../../../docs/specification/adr/adr-021.md) D1);
    /// the key decides only **which** directory, which is what lets two builds
    /// that differ in a way Cargo would answer by rebuilding - a different
    /// codegen table, a different toolchain - coexist instead of evicting one
    /// another (D7, §4's "dimensions coexist; they do not share").
    /// **Which tree, and the pruning that keeps the rest from piling up.** A new
    /// toolchain, target or codegen table starts a new tree, and nothing ever
    /// took an old one away - measured, 1.7 GB in a user cache and 13 GB in the
    /// one the project tests share, with a build then failing for want of disk.
    /// Coexisting is right (D7); coexisting forever is the leak. See
    /// [`cache::prune`].
    pub fn rlib_cache(
        &self,
        target: &str,
        codegen: &Codegen,
        features: &str,
        cpu: &str,
    ) -> PathBuf {
        let key = Key::sysroot(
            env!("NIKAIA_RUSTC_VERSION"),
            target,
            &codegen.render(),
            features,
            cpu,
        );
        let cache = Layout::user_cache_dir();
        // A miss here takes the seed's tree where `NIKAIA_CACHE_SEED` names
        // one (`sysroot_rlib_seeded`, #3240).
        block_on(sysroot_cache::sysroot_rlib_seeded(
            &cache,
            key.as_str(),
            &Host,
        ));
        let tree = cache.join("rlib").join(key.as_str());
        // Marked in use, and held, *before* anything prunes, so this build's
        // own tree can never be the one that goes.
        cache::use_entry(&tree);
        tree
    }
}

/// **The CPU levels `--cpu` takes for `triple`**, the baseline first
/// (`sysroot_cpu_levels`, ADR-002 D6).
pub fn cpu_levels(triple: &str) -> Result<Vec<String>> {
    sysroot_cache::sysroot_cpu_levels(triple, &Host).map_err(|e| anyhow::anyhow!("{e}"))
}

/// **What `native` means on this machine** (`sysroot_native_cpu`, ADR-002
/// D6), asked of `rustc` once a process.
pub fn native_cpu(triple: &str) -> Result<String> {
    // Asked once a process: the key is read for each lowering and each cache.
    static ASKED: std::sync::Mutex<BTreeMap<String, String>> =
        std::sync::Mutex::new(BTreeMap::new());
    if let Some(known) = ASKED.lock().ok().and_then(|held| held.get(triple).cloned()) {
        return Ok(known);
    }
    let said = rustc_cpus(triple, &["--print", "cfg", "-C", "target-cpu=native"])?;
    let key = sysroot_cache::sysroot_native_cpu(&said);
    if let Ok(mut held) = ASKED.lock() {
        held.insert(triple.to_text(), key.clone());
    }
    Ok(key)
}

/// `rustc --print target-cpus` for `triple`, with `more` arguments, started
/// where every tool is (ADR-325 D1).
fn rustc_cpus(triple: &str, more: &[&str]) -> Result<String> {
    let out = std::process::Command::new("rustc")
        .current_dir(Layout::where_tools_start())
        .args(["--print", "target-cpus", "--target", triple])
        .args(more)
        .output()
        .with_context(|| format!("asking `rustc` for the CPUs of `{triple}`"))?;
    if !out.status.success() {
        anyhow::bail!(
            "`rustc` names no CPUs for `{triple}`: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout))
}

/// What the machine's codegen table asked for, as a key dimension.
///
/// A rendered string rather than a struct of known keys on purpose: whatever
/// `[build.<target>]` grows - `codegen-units` being the latest - becomes
/// a dimension of the compiled `std` in the same commit that adds it, with
/// nothing here to remember to update. That is [ADR-021](../../../docs/specification/adr/adr-021.md)
/// D13's obligation kept by construction rather than by discipline.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Codegen {
    table: BTreeMap<String, String>,
}

impl Codegen {
    /// The `[build.<target>]` table of the machine this build chose, plus the
    /// panic strategy - which is not a choice (ADR-037 D1) but does change the
    /// code, so it belongs in the key beside the choices.
    pub fn new(table: &BTreeMap<String, toml::Value>, panic: &str) -> Codegen {
        let mut rendered: BTreeMap<String, String> = table
            .iter()
            .map(|(key, value)| (key.clone(), value.to_text()))
            .collect();
        rendered.insert("panic".to_text(), panic.to_text());
        Codegen { table: rendered }
    }

    /// One line per key, in key order, so the same table renders the same way
    /// however it was read.
    fn render(&self) -> String {
        nikaia_compiler::sysroot_package::sysroot_package_render(&self.table)
    }
}

/// Lower one of `std`'s Nikaia modules to the Rust that is committed beside it.
///
/// **One setting, and that is now a promise rather than an accident.** The
/// build switches reach this as `target = x86_64-linux` (named, not defaulted,
/// since the default is the host), whatever the consuming program is built
/// at, because there is one compiled `std` per
/// machine and the Nikaia half of it is lowered
/// once, at release time. Nobody decided that while it was a build script; it is
/// decided now (ADR-002 D4), and it is sound for exactly as long as **nothing
/// switch-sensitive appears in `std`'s `.nika` files**.
///
/// **`Shared` is what would break it**, and it has been on both sides of that
/// sentence. [ADR-037](../../../docs/specification/adr/adr-037.md) D3 made it
/// `Rc` at one user thread and `Arc` at several; D6 took the
/// representation off the switch and it was safe here for as long as that held;
/// [ADR-312](../../../docs/specification/adr/adr-312.md) D10 put the **emission**
/// back on it - at one user thread every count is the cheap one, because nothing
/// can cross there and D1 closed the last way out of the program. So a `Shared`
/// in a `.nika` file here would be lowered once with the cheap count and handed
/// to a program built at `yes`: a `std` that cannot cross a thread inside a
/// program that may.
///
/// What is *not* switch-sensitive is the **verdict** - whether a value may cross
/// at all - which `contracts::send` answers from a type and a destination and
/// never from the switch ([ADR-312](../../../docs/specification/adr/adr-312.md)
/// D1). That is what keeps `std`'s *ledger* sound across builds; it is the
/// lowered bytes this constraint is about. The constraint is checked rather than
/// only written down:
/// `tests/sysroot.rs::stds_nikaia_half_lowers_the_same_at_both_switches` lowers
/// every module at both settings and requires the bytes to agree, so the day
/// something switch-sensitive arrives it is a red build and not a miscompile.
pub fn lower_std_module(path: &Path) -> Result<String> {
    let source =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let parsed = crate::parser::parse_to_ast(&source)
        .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    // **Checked before it is lowered**, which it was not, and
    // [Part III C.1](../../../docs/specification/30-nikaia-tooling.md) is what
    // that cost: a module this compiler would refuse a *program* for lowered in
    // silence, and `rustc` was left to complain about the generated file. It
    // happened — `tools/rust.nika` had a grammar action calling a function that
    // could pause, which `NK2209` exists to refuse, and what a reader saw was
    // *`await` is only allowed inside `async` functions*.
    //
    // The library is `std`'s own shipped ledger, which is what a module of it
    // is compiled against anyway, and the checks that need a project — a
    // manifest's boundary, an allowlist, a package's other units — have nothing
    // to say about a file that is one unit and depends on nothing.
    let library = crate::contracts::std_library();
    let beside: Vec<&crate::parser::Parsed> = Vec::new();
    let units: Vec<&crate::parser::Parsed> = vec![&parsed];
    let own = crate::contracts::infer_package(&units, &library);
    let mut checked = crate::check::check_against(
        &parsed,
        &beside,
        &own,
        &library,
        &std::collections::BTreeSet::new(),
        &crate::check::Newly::new(),
        &crate::assets::Reads::none(),
    );
    checked.findings = nikaia_compiler::project_check::project_check_adjusted(
        std::mem::take(&mut checked.findings),
        &checked.facts,
        true,
        &BTreeSet::new(),
    );
    nikaia_compiler::project_check::project_check_denied(&mut checked.findings);
    let refusals: Vec<&nikaia_compiler::check_state::CheckFinding> = checked
        .findings
        .iter()
        .filter(|finding| {
            matches!(
                finding.severity,
                nikaia_compiler::check_state::CheckSeverity::Error
            )
        })
        .collect();
    let pauses = crate::ledger_columns::sync_check(&parsed, &own, &library, &checked.methods);
    if !refusals.is_empty() || !pauses.is_empty() {
        let mut said = String::new();
        if !refusals.is_empty() {
            said.push_str(&every_refusal(path, &source, &refusals));
        }
        said.push_str(&sync_refusals(path, &source, &pauses));
        anyhow::bail!("{said}");
    }
    let lowered = crate::emit::emit_std_against(
        &parsed,
        &beside,
        &std::sync::Arc::new(own),
        &std::sync::Arc::new(nikaia_compiler::ty::Ledger::blank()),
    )
    .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    Ok(lowered.rust)
}

/// **Every refusal of a file, as `nikaia check` says them** (#575): in file
/// order, each with its place, its notes and its help. A file with ten
/// findings cost ten cycles when only the first was reported, and each cycle
/// can be a rebuild.
fn every_refusal(
    path: &Path,
    source: &str,
    refusals: &[&nikaia_compiler::check_state::CheckFinding],
) -> String {
    struct Render;
    impl nikaia_compiler::sysroot_package::SysrootPackageHost for Render {
        fn render_finding(
            &self,
            finding: &nikaia_compiler::check_state::CheckFinding,
            path: &str,
            source: &str,
        ) -> String {
            crate::diagnostics::render_finding(finding, path, source)
        }
    }
    nikaia_compiler::sysroot_package::sysroot_package_every_refusal(
        &path.display().to_text(),
        source,
        refusals,
        &Render,
    )
}

/// **Every broken `sync` promise of a file** (`NK2202`, #1387), as
/// `nikaia check` says them, in file order; empty where there is none.
fn sync_refusals(path: &Path, source: &str, pauses: &[nikaia_compiler::sync::Violation]) -> String {
    let shown = path.display().to_text();
    pauses
        .iter()
        .map(|pause| crate::diagnostics::render_sync_violation(pause, &shown, source))
        .collect()
}

/// **The toolchain's Nikaia, lowered as the one package it is** (ADR-294).
///
/// Every `.nika` in `dir` is checked with the others beside it and against
/// `std`'s ledger and the tools' described one (ADR-294 D9.3), as the files of
/// a program's package are, and lowered into one Rust file: one preamble, then
/// each file's items, then one module per file that names what that file
/// offers - `compiler::ty::Ty`, `compiler::ledger::read` - so a Rust caller still
/// says which file a name is in, and the name is one name underneath.
///
/// **At the build every program has** ([ADR-363](../../../docs/specification/adr/adr-363.md)
/// D1, ADR-threads-v3 D1): only the compiler runs this code, and the
/// compiler may be concurrent (Part I 1.2); there is no setting of its own.
pub fn lower_compiler(dir: &Path) -> Result<Package> {
    lower_compiler_at(dir, tools_build())
}

/// The build the toolchain's package is lowered at (ADR-363 D1).
pub fn tools_build() -> crate::emit::Build {
    crate::emit::Build {
        target: crate::emit::Target::X86_64Linux,
        // **The D26 default** ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md) D12).
        bounds: crate::bounds::BoundsChecks::Removed,
        overflow: crate::bounds::OverflowChecks::Removed,
        ..crate::emit::Build::default()
    }
}

/// The same at a given build, for a test that lowers the package at another
/// setting than [`tools_build`].
pub fn lower_compiler_at(dir: &Path, build: crate::emit::Build) -> Result<Package> {
    lower_package(
        &tools_sources(dir)?,
        &ToolsManifest::of(dir)?,
        build,
        None,
        &LoweredBefore::none(),
        &mut 0,
        true,
    )
    .map(|(package, _)| package)
}

/// **What a toolchain package's [`TOOLS_MANIFEST`] says** (#1976), read
/// with [`crate::manifest::Manifest`] as a project's: the one source of what
/// the package is. A directory with no manifest says nothing.
#[derive(Debug, Default)]
struct ToolsManifest {
    /// The manifest read, where there is one: a key of the package.
    path: Option<PathBuf>,
    /// The packages it depends on (#1163), by the name its files `use`, with
    /// the directory each stands in, resolved against the manifest's.
    dependencies: Vec<ToolsDependency>,
    /// `[package] within = "std"`: checked as `std` is.
    within_std: bool,
    /// `[package] described`, resolved: the ledger it is checked against.
    described: Option<PathBuf>,
}

impl ToolsManifest {
    fn of(dir: &Path) -> Result<ToolsManifest> {
        let manifest = dir.join(TOOLS_MANIFEST);
        if !manifest.is_file() {
            return Ok(ToolsManifest::default());
        }
        let read = crate::manifest::Manifest::read(&manifest)?;
        let dependencies = read
            .dependencies()
            .iter()
            .map(|(name, dependency)| match dependency {
                crate::manifest::Dependency::Path(path) => Ok(ToolsDependency {
                    name: name.clone(),
                    root: dir.join(path),
                    lowered: read.dependency_crate(name),
                    ledger: None,
                }),
                _ => Err(anyhow::anyhow!(
                    "{}: `{name}` is not a Nikaia package named by `path`, the only kind the \
                     toolchain's package depends on",
                    manifest.display()
                )),
            })
            .collect::<Result<_>>()?;
        Ok(ToolsManifest {
            dependencies,
            within_std: read.within_std(),
            described: read.described(),
            path: Some(manifest),
        })
    }

    /// Whether the described ledger is the crate's own Rust: the file
    /// ADR-rust-boundary-1 D25 names `crate.contracts` (ADR-294 D23).
    fn described_is_own_rust(&self) -> bool {
        self.described
            .as_deref()
            .and_then(Path::file_name)
            .is_some_and(|name| name == "crate.contracts")
    }

    /// The text of the described ledger, empty where it names none.
    fn described_text(&self) -> Result<String> {
        match &self.described {
            Some(path) => std::fs::read_to_string(path)
                .map(String::from)
                .with_context(|| format!("reading {}", path.display())),
            None => Ok(String::new()),
        }
    }
}

/// **A package a toolchain package depends on** (#1163), by the name its
/// files `use`.
#[derive(Debug, Clone)]
struct ToolsDependency {
    /// The name its files `use`.
    name: String,
    /// The directory the manifest names, resolved against the manifest's.
    root: PathBuf,
    /// `crate = "…"`: the Cargo crate its Nikaia is already lowered into
    /// (ADR-toolchain-package-reach-v1 D1). Such a package is a toolchain
    /// package, its manifest beside its files in `root`, as `lower-std`
    /// lowers it first.
    lowered: Option<String>,
    /// Its ledger, where this run inferred it already and keeps no cache
    /// ([`walk_std`]).
    ledger: Option<std::sync::Arc<nikaia_compiler::ty::Ledger>>,
}

impl ToolsDependency {
    /// Its manifest's directory: `root`.
    fn manifest(&self) -> Result<ToolsManifest> {
        ToolsManifest::of(&self.root)
    }

    /// Its files: `root/src`, or `root` itself for a package lowered
    /// elsewhere, whose manifest stands beside them.
    fn sources(&self) -> Result<Vec<PathBuf>> {
        match self.lowered {
            Some(_) => tools_sources(&self.root),
            None => tools_sources(&self.root.join("src")),
        }
    }
}

/// **Each dependency's ledger as its own package infers it** (#1163), by
/// name, and the names: what a file of the package that `use`s one is checked
/// against, without lowering it.
#[allow(clippy::type_complexity)]
fn dependency_ledgers(
    dir: &Path,
) -> Result<(BTreeSet<String>, Vec<(String, nikaia_compiler::ty::Ledger)>)> {
    let mut names = BTreeSet::new();
    let mut ledgers = Vec::new();
    for dependency in ToolsManifest::of(dir)?.dependencies {
        let (_, _, parsed, _) = read_tools_package(&dependency.sources()?)?;
        let (_, library, _) = tools_library(&dependency.manifest()?)?;
        let name = dependency.name;
        let units: Vec<&crate::parser::Parsed> = parsed.iter().collect();
        let (own, _, _) = crate::contracts::infer_package_beside(&units, &[], &[], &library);
        names.insert(name.clone());
        ledgers.push((name, own));
    }
    Ok((names, ledgers))
}

/// The files `lower-std` keys a package on: its own, its dependencies'
/// manifest and every file of each dependency.
fn tools_inputs(dir: &Path, paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut inputs = Vec::from(paths);
    // **And its book, where it has one** (#3444): what a file lowers to
    // depends on the answers `nikaia.proofs` holds, so a book changed alone
    // (a `--search-unproved` run committed) lowers the package again.
    let book = dir.join(crate::proofs::FILE);
    if book.is_file() {
        inputs.push(book);
    }
    let manifest = ToolsManifest::of(dir)?;
    inputs.extend(manifest.path.clone());
    inputs.extend(manifest.described.clone());
    for dependency in manifest.dependencies {
        // **A package lowered elsewhere is read for its ledger** (ADR-toolchain-
        // package-reach-v1 D2): what that ledger is follows from all it is
        // lowered from, its book and its own dependencies too.
        if dependency.lowered.is_some() {
            inputs.extend(tools_inputs(&dependency.root, &dependency.sources()?)?);
            continue;
        }
        let theirs = dependency.manifest()?;
        inputs.extend(theirs.path.clone());
        inputs.extend(theirs.described.clone());
        inputs.extend(dependency.sources()?);
    }
    Ok(inputs)
}

/// The package's files: every `.nika` in `dir`, sorted.
fn tools_sources(dir: &Path) -> Result<Vec<PathBuf>> {
    listed(sysroot_cache::sysroot_nika_in(dir), || {
        format!("reading {}", dir.display())
    })
}

/// **The tools package from these files, in this order** (#581 step 9): what
/// a file lowers to depends on the package, never on where the file stands in
/// the list; only the order of the sections follows it.
pub fn lower_compiler_files(paths: &[PathBuf], build: crate::emit::Build) -> Result<Package> {
    lower_compiler_files_on(paths, build, None)
}

/// The same on `threads` threads, or as [`in_parallel`] decides for `None`:
/// the bytes are the same at every count (#667).
pub fn lower_compiler_files_on(
    paths: &[PathBuf],
    build: crate::emit::Build,
    threads: Option<usize>,
) -> Result<Package> {
    // The manifest is that of the directory the files stand in (#1163).
    let manifest = match paths.first().and_then(|path| path.parent()) {
        Some(dir) => ToolsManifest::of(dir)?,
        None => ToolsManifest::default(),
    };
    lower_package(
        paths,
        &manifest,
        build,
        threads,
        &LoweredBefore::none(),
        &mut 0,
        true,
    )
    .map(|(package, _)| package)
}

/// **The package's files read and parsed**: each file's size and text, and
/// its parse with the package's text tiers refined over all of them, and
/// what the tiers read of the files beside (a file's key reads it per name,
/// #1909); refused where a name is declared twice (ADR-286 D1).
#[allow(clippy::type_complexity)]
fn read_tools_package(
    paths: &[PathBuf],
) -> Result<(
    Vec<usize>,
    Vec<String>,
    Vec<crate::parser::Parsed>,
    nikaia_compiler::text_tiers_write::TierBeside,
)> {
    let mut sizes: Vec<usize> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    for path in paths {
        let source =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        sizes.push(source.len());
        texts.push(String::from(source));
    }
    // **Each file parsed on its own thread** (#1277): a parse reads only its
    // text and makes its own interner; the largest first, the answers in file
    // order. What it builds is numbered by the file and not by the thread that
    // comes first (`walker_ids`), here and in the refining below: a walk
    // `lower-std` kept is keyed by the numbers (#4715).
    let ids =
        |job: usize| nikaia_compiler::walker_kept::walker_ids(job as i64, 2 * paths.len() as i64);
    let mut order: Vec<usize> = (0..paths.len()).collect();
    order.sort_by_key(|at| std::cmp::Reverse(sizes[*at]));
    let mut parsed: Vec<crate::parser::Parsed> = in_parallel(&order, None, |at| {
        nikaia_std::node_id::within(ids(at), || crate::parser::parse_unrefined(&texts[at]))
            .map_err(|e| anyhow::anyhow!("{}: {e}", paths[at].display()))
    })
    .into_iter()
    .collect::<Result<_>>()?;
    // **What a file says of the others' grammars** (#3583).
    let mut files: Vec<&mut crate::parser::Parsed> = parsed.iter_mut().collect();
    crate::parser::complete_package(&mut files)
        .map_err(|(at, e)| anyhow::anyhow!("{}: {e}", paths[at].display()))?;
    drop(files);
    // **The package's text tiers, once all its files are parsed** (ADR-text-representation-v2
    // D17, #956): a file reads the published fields of the others.
    let beside = {
        let read: Vec<&crate::parser::Parsed> = parsed.iter().collect();
        crate::text_tiers::beside_fields(&read, BTreeMap::new())
    };
    let mut origins = crate::modules::Origins::default();
    for (at, one) in parsed.iter_mut().enumerate() {
        origins.place(one, &paths[at], &texts[at], false);
    }
    // A file's refining reads `beside` and writes the file alone (#2154).
    let held: Vec<_> = parsed.iter_mut().map(std::sync::Mutex::new).collect();
    in_parallel(&order, None, |at| {
        nikaia_std::node_id::within(ids(paths.len() + at), || {
            let mut one = held[at].lock().unwrap_or_else(|e| e.into_inner());
            crate::text_tiers::refine_with(&mut one, &beside)
        })
    });
    drop(held);
    // **One package, one namespace** (ADR-286 D1), as a project's files are.
    let files: Vec<(&Path, &crate::parser::Parsed, &str)> = paths
        .iter()
        .zip(parsed.iter().zip(texts.iter()))
        .map(|(path, (parsed, text))| (path.as_path(), parsed, text.as_str()))
        .collect();
    crate::modules::declared_once(&files)?;
    drop(files);
    Ok((sizes, texts, parsed, beside))
}

/// **The ledger a toolchain package is checked against**: the described one
/// its manifest names (#1976, blank where it names none), `std` with the
/// described entries over it, and whether the file check's facts may serve
/// the emitter.
fn tools_library(
    manifest: &ToolsManifest,
) -> Result<(
    nikaia_compiler::ty::Ledger,
    nikaia_compiler::ty::Ledger,
    bool,
)> {
    let described = match &manifest.described {
        Some(path) => nikaia_compiler::ledger::read(&manifest.described_text()?)
            .map_err(|refusal| anyhow::anyhow!("{refusal}"))
            .with_context(|| format!("the described ledger {}", path.display()))?,
        None => nikaia_compiler::ty::Ledger::blank(),
    };
    let mut library = crate::contracts::std_library();
    library.types.extend(described.types.clone());
    library.functions.extend(described.functions.clone());
    // **The file check's facts serve the emitter** when its library is the
    // one `check::propagation_against` builds: there `std` wins a collision
    // with a described name, here the described one does, so the two are the
    // same ledger exactly when no name is in both.
    let std = crate::build_state::std_ledger();
    let facts_reusable = !described
        .functions
        .keys()
        .any(|k| std.functions.contains_key(k))
        && !described.types.keys().any(|k| std.types.contains_key(k));
    Ok((described, library, facts_reusable))
}

/// **A tools file checked as `lower-std` checks it** (Part III C.1): with the
/// package beside it, and, in a package `within = "std"` (#1976), `assume`
/// refused and `std`'s helpers reached.
fn check_tools_file(
    unit: &crate::parser::Parsed,
    beside: &[&crate::parser::Parsed],
    own: &nikaia_compiler::ty::Ledger,
    library: &nikaia_compiler::ty::Ledger,
    packages: &BTreeSet<String>,
    within_std: bool,
    package: Option<&crate::check::PackageFacts>,
) -> crate::check::Checked {
    let mut checked = crate::check::check_against_in(
        unit,
        beside,
        own,
        library,
        packages,
        &crate::check::Newly::new(),
        &crate::assets::Reads::none(),
        package,
    );
    checked.findings = nikaia_compiler::project_check::project_check_adjusted(
        std::mem::take(&mut checked.findings),
        &checked.facts,
        within_std,
        &BTreeSet::new(),
    );
    // **`--deny-warnings` refuses a warning in a file of `std` too** (#4269).
    nikaia_compiler::project_check::project_check_denied(&mut checked.findings);
    checked
}

/// **`nikaia lower-std --bounds`** (#1053): the `--bounds` report of each file
/// of the tools package, each checked with the package beside it and against
/// the package's ledger, as `lower-std` checks it. A file the check refuses is
/// one line, `refused: <path>`. Nothing is written and no cache is read: the
/// report needs the walk (but see `--findings`). The `runtime` package and the `std` modules are
/// left out.
///
/// **`--asserts` beside it** (#1053 step 9): `bounds_report` and
/// `asserts_report` say which blocks each file prints, the `--bounds` one
/// first, then the `check --asserts` one (`check_claims_report`), so that
/// `scripts/proved.nika` can count the claims left at run time too. The
/// claims are read as the tools build reads them: an unproved one is
/// refused (`check_against` refuses it, ADR-contracts-v1 D29).
///
/// **`--findings`** (#1625) adds each file's warnings, one line each with
/// its code (`findings_report`), after the other blocks; a refused file
/// stays the one `refused:` line. Asked alone, it reads the package's book and
/// takes the walks this compiler's walker kept, as `lower-std` does (#2154):
/// no warning needs the walk itself.
pub fn bounds_tools(
    sysroot: &Sysroot,
    bounds: crate::bounds::BoundsChecks,
    overflow: crate::bounds::OverflowChecks,
    through_loops: bool,
    [bounds_report, asserts_report, findings_report]: [bool; 3],
) -> Result<String> {
    let paths = tools_sources(&sysroot.tools_dir())?;
    let (sizes, texts, parsed, _) = read_tools_package(&paths)?;
    let manifest = ToolsManifest::of(&sysroot.tools_dir())?;
    let findings_alone = findings_report && !bounds_report && !asserts_report;
    let book = match manifest.path.as_deref().and_then(Path::parent) {
        Some(root) if findings_alone => {
            walk_as_ours(sysroot);
            Some(crate::proofs::Book::read(root))
        }
        _ => None,
    };
    let (_, mut library, _) = tools_library(&manifest)?;
    let (packages, theirs) = dependency_ledgers(&sysroot.tools_dir())?;
    for (name, ledger) in &theirs {
        nikaia_compiler::ledger_ops::absorb_into(
            &mut library,
            Some(name),
            &Default::default(),
            &ledger,
        );
    }
    let units: Vec<&crate::parser::Parsed> = parsed.iter().collect();
    // Each file proved in its place, as `lower-std` does: a reason names the
    // file a call stands in (#5216).
    let files = paths.iter().cloned().zip(texts.iter().cloned()).collect();
    let infer = || {
        crate::proofs::with_units(files, || {
            crate::contracts::infer_package_beside(&units, &[], &[], &library)
        })
    };
    let (mut own, _, _) = match book {
        Some(book) => crate::proofs::with_book(book, infer).0,
        None => infer(),
    };
    for (name, ledger) in theirs {
        nikaia_compiler::ledger_ops::absorb_into(
            &mut own,
            Some(&name),
            &Default::default(),
            &ledger,
        );
    }
    // **What every file check reads alike, made once** (#2685).
    let facts = crate::check::PackageFacts::of(&units, &own, &library);
    let report_one = |at: usize| -> String {
        let beside: Vec<&crate::parser::Parsed> = parsed
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| other)
            .collect();
        let checked = check_tools_file(
            &parsed[at],
            &beside,
            &own,
            &library,
            &packages,
            manifest.within_std,
            facts.as_ref(),
        );
        let path = paths[at].display().to_text();
        let refused =
            checked.findings.iter().any(|finding| {
                matches!(
                    finding.severity,
                    nikaia_compiler::check_state::CheckSeverity::Error
                )
            }) || !crate::ledger_columns::sync_check(&parsed[at], &own, &library, &checked.methods)
                .is_empty();
        if refused {
            return format!("refused: {path}\n");
        }
        let mut out = String::new();
        if bounds_report {
            out.push_str(&crate::bounds_report::report_checked(
                &parsed[at],
                &beside,
                &texts[at],
                &path,
                &checked,
                &own,
                &library,
                bounds,
                overflow,
                through_loops,
                // The tools refuse an unproved claim (ADR-contracts-v1 D29).
                false,
            ));
        }
        if asserts_report {
            let (derived, rules) = crate::bounds_report::derived(
                &parsed[at],
                &beside,
                &texts[at],
                &checked,
                &own,
                &library,
                through_loops,
            );
            out.push_str(&nikaia_compiler::check_facts::check_claims_report(
                &checked.facts.claims,
                &texts[at],
                &path,
                &checked.facts.published,
                &derived,
                &rules,
                false,
                true,
            ));
        }
        if findings_report {
            out.push_str(&nikaia_compiler::findings::findings_report(
                &checked.findings,
                &texts[at],
                &path,
            ));
        }
        out
    };
    // The largest first, as `lower-std` does; `in_parallel` answers in file
    // order whatever the order of the work.
    let mut order: Vec<usize> = (0..paths.len()).collect();
    order.sort_by_key(|at| std::cmp::Reverse(sizes[*at]));
    Ok(in_parallel(&order, None, report_one).into_iter().collect())
}

/// **`nikaia lower-std --terminates` and `--stack`** (ADR-termination-v1,
/// #1577): the reports over each toolchain package and each `std` module,
/// every one a package of its own, as `lower-std` lowers them; each under a
/// line `== <path>`. Nothing is written.
pub fn recursion_toolchain(sysroot: &Sysroot, asked: [bool; 2]) -> Result<String> {
    let mut out = String::new();
    for module in sysroot.std_modules()? {
        let library = crate::contracts::std_library();
        out.push_str(&recursion_package(
            &module,
            std::slice::from_ref(&module),
            &ToolsManifest {
                within_std: true,
                ..Default::default()
            },
            library,
            &nikaia_compiler::ty::Ledger::blank(),
            &[],
            asked,
        )?);
    }
    for package in sysroot.toolchain_packages() {
        if !package.is_dir() {
            continue;
        }
        let manifest = ToolsManifest::of(&package)?;
        let (described, mut library, _) = tools_library(&manifest)?;
        let theirs = dependency_ledgers(&package)?.1;
        if manifest.described_is_own_rust() {
            for name in described.functions.keys() {
                if let Some(contract) = library.functions.get_mut(name) {
                    contract.public = true;
                }
            }
        }
        out.push_str(&recursion_package(
            &package,
            &tools_sources(&package)?,
            &manifest,
            library,
            &described,
            &theirs,
            asked,
        )?);
    }
    Ok(out)
}

/// The reports of [`recursion_toolchain`] over one package, its files checked
/// as `lower-std` checks them (`lower_package`).
#[allow(clippy::too_many_arguments)]
fn recursion_package(
    named: &Path,
    paths: &[PathBuf],
    manifest: &ToolsManifest,
    mut library: nikaia_compiler::ty::Ledger,
    described: &nikaia_compiler::ty::Ledger,
    theirs: &[(String, nikaia_compiler::ty::Ledger)],
    asked: [bool; 2],
) -> Result<String> {
    let (sizes, texts, parsed, _) = read_tools_package(paths)?;
    for (name, ledger) in theirs {
        nikaia_compiler::ledger_ops::absorb_into(
            &mut library,
            Some(name),
            &Default::default(),
            ledger,
        );
    }
    let units: Vec<&crate::parser::Parsed> = parsed.iter().collect();
    let (mut own, _) = crate::contracts::infer_package_checked(&units, &library);
    for (name, ledger) in theirs {
        nikaia_compiler::ledger_ops::absorb_into(&mut own, Some(name), &Default::default(), ledger);
    }
    let mut packages: BTreeSet<String> = theirs.iter().map(|(name, _)| name.clone()).collect();
    if manifest.described_is_own_rust() {
        packages.extend(
            described
                .functions
                .keys()
                .chain(described.types.keys())
                .filter_map(|name| name.split_once("::").map(|(head, _)| head.to_text())),
        );
    }
    let facts = crate::check::PackageFacts::of(&units, &own, &library);
    let mut order: Vec<usize> = (0..paths.len()).collect();
    order.sort_by_key(|at| std::cmp::Reverse(sizes[*at]));
    let checked = in_parallel(&order, None, |at| {
        let beside: Vec<&crate::parser::Parsed> = parsed
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| other)
            .collect();
        check_tools_file(
            &parsed[at],
            &beside,
            &own,
            &library,
            &packages,
            manifest.within_std,
            facts.as_ref(),
        )
    });
    let paths: Vec<String> = paths.iter().map(|path| path.display().to_text()).collect();
    let reports = crate::recursion_report::reports(
        &units,
        &texts.iter().map(|text| text.as_str()).collect::<Vec<_>>(),
        &paths,
        &checked,
        &own,
        &library,
        asked,
    );
    let named = named.display().to_text();
    Ok(crate::recursion_section(&named, &paths, &checked, &reports))
}

/// The same with the per-file cache of [`LoweredBefore`]: `reused` counts the
/// files taken from it. A file's key is its own text and what of the package
/// its text names (#1909, `sysroot_named_key`): the others' declarations,
/// ledger rows, call graph rows and tier facts it reaches by name, and not
/// the others' bodies, so a body change lowers one file and a signature
/// change lowers the files that name it.
///
/// **A dependency is lowered first, as a package of its own** (#1163), and
/// its ledger absorbed under its name, as a project absorbs one (ADR-286
/// D15): the package's files `use` it and write `json::parse`. The answer is
/// the package with its dependencies' files under it, and its own ledger.
///
/// **With the package's `nikaia.proofs` open** (#2931, ADR-270 D4): every
/// question is answered from the book where it holds an answer that checks,
/// and the book as asked comes back with the package. A dependency's book
/// is its own (D23): read for its files, and not written, so `writes` is
/// `false` for it and a file of it the cache answers needs no record of
/// what it asked.
fn lower_package(
    paths: &[PathBuf],
    manifest: &ToolsManifest,
    build: crate::emit::Build,
    threads: Option<usize>,
    cache: &LoweredBefore,
    reused: &mut usize,
    writes: bool,
) -> Result<(Package, nikaia_compiler::ty::Ledger)> {
    let Some(root) = manifest.path.as_deref().and_then(Path::parent) else {
        return lower_package_in_book(paths, manifest, build, threads, cache, reused, false);
    };
    let (lowered, book) = crate::proofs::with_book(crate::proofs::Book::read(root), || {
        lower_package_in_book(paths, manifest, build, threads, cache, reused, writes)
    });
    lowered.map(|(package, ledger)| {
        let proofs = Some(book);
        (Package { proofs, ..package }, ledger)
    })
}

/// **The ledger of a package lowered elsewhere** (ADR-toolchain-package-reach-v1
/// D2): the one [`lower_package`] infers of it as its own manifest says, with
/// its own dependencies, kept in the cache under everything it is lowered
/// from (`tools_inputs`), so a dependent changed alone reads it back and
/// infers nothing of it again. Its files are not kept: they are its crate's.
fn lowered_elsewhere_ledger(
    dependency: &ToolsDependency,
    build: crate::emit::Build,
    threads: Option<usize>,
    cache: &LoweredBefore,
) -> Result<nikaia_compiler::ty::Ledger> {
    if let Some(known) = &dependency.ledger {
        return Ok((**known).clone());
    }
    let sources = dependency.sources()?;
    let key = tools_inputs(&dependency.root, &sources)
        .ok()
        .and_then(|inputs| cache.key("lowered-elsewhere-ledger-v1", &inputs));
    if let Some(kept) = cache
        .get(key.as_deref())
        .and_then(|text| sysroot_cache::sysroot_ledger_read(&text))
    {
        return Ok(kept.ledger);
    }
    let manifest = dependency.manifest()?;
    let (_, ledger) = lower_package(&sources, &manifest, build, threads, cache, &mut 0, false)?;
    keep_lowered_elsewhere_ledger(cache, key.as_deref(), &ledger);
    Ok(ledger)
}

/// **The ledger [`lowered_elsewhere_ledger`] reads back, kept under `key`**:
/// by it on a miss, and by `lower_std` for each toolchain package it lowered
/// (#4261), so a later package of the same run that reads one as lowered
/// elsewhere does not infer it a second time.
fn keep_lowered_elsewhere_ledger(
    cache: &LoweredBefore,
    key: Option<&str>,
    ledger: &nikaia_compiler::ty::Ledger,
) {
    // Only the ledger is read back: the trust the text says is not this
    // entry's.
    let trust = nikaia_compiler::ty::Provenance::Trusted;
    if let Some(text) = sysroot_cache::sysroot_ledger_text(ledger, &trust, &[]) {
        cache.put(key, &text);
    }
}

/// **The ledger of a package lowered elsewhere, for a dependent's check**
/// (ADR-toolchain-package-reach-v1 D2): [`lowered_elsewhere_ledger`] of the
/// package `name` at `root`, lowered into the crate `lowered`, read from and
/// kept in the cache `lower-std` keeps it in.
pub fn lowered_elsewhere_ledger_at(
    name: &str,
    root: &Path,
    lowered: &str,
) -> Result<nikaia_compiler::ty::Ledger> {
    let dependency = ToolsDependency {
        name: name.to_text(),
        root: root.to_path_buf(),
        lowered: Some(lowered.to_text()),
        ledger: None,
    };
    lowered_elsewhere_ledger(&dependency, tools_build(), None, &LoweredBefore::open())
}

/// [`lower_package`] on the book this thread has open; `writes` where it is the
/// book `lower-std` writes, whose answers a file the cache answers keeps.
fn lower_package_in_book(
    paths: &[PathBuf],
    manifest: &ToolsManifest,
    build: crate::emit::Build,
    threads: Option<usize>,
    cache: &LoweredBefore,
    reused: &mut usize,
    writes: bool,
) -> Result<(Package, nikaia_compiler::ty::Ledger)> {
    let mut theirs: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut ledgers: Vec<(String, nikaia_compiler::ty::Ledger)> = Vec::new();
    let mut elsewhere: Vec<(String, String)> = Vec::new();
    for dependency in &manifest.dependencies {
        let (name, root) = (&dependency.name, &dependency.root);
        // **A package lowered elsewhere** (ADR-toolchain-package-reach-v1 D2,
        // D3): only its ledger is read, and its files are its crate's.
        if let Some(lowered) = &dependency.lowered {
            let ledger = lowered_elsewhere_ledger(dependency, build, threads, cache)
                .with_context(|| format!("the ledger of `{name}` ({})", root.display()))?;
            elsewhere.push((name.clone(), lowered.clone()));
            ledgers.push((name.clone(), ledger));
            continue;
        }
        let sources = dependency.sources()?;
        // Its files are not the package's: `reused` counts the package's own.
        // It is lowered as its own manifest says, and its dependencies are
        // its own build's.
        let theirs_said = ToolsManifest {
            dependencies: Vec::new(),
            ..dependency.manifest()?
        };
        // Its walks are its own package's, not this one's (ADR-check-walk-v1 D8).
        let (package, ledger) = crate::proofs::without_walks(|| {
            lower_package(&sources, &theirs_said, build, threads, cache, &mut 0, false)
        })
        .with_context(|| format!("lowering the dependency `{name}` ({})", root.display()))?;
        theirs.push((name.clone(), package.files));
        ledgers.push((name.clone(), ledger));
    }
    let mut packages: BTreeSet<String> = ledgers.iter().map(|(name, _)| name.clone()).collect();
    let mut timer = sysroot_cache::sysroot_phases_from_env();
    let (sizes, texts, parsed, beside) = read_tools_package(paths)?;
    timer.lap("parse");
    // **The bundle a `comptime` links against, started now** (#4407): it
    // builds while the ledger is inferred, not alone in a file's check.
    crate::comptime_run::bundle_ahead_for(&parsed);
    let (described, mut library, facts_reusable) = tools_library(manifest)?;
    let described = std::sync::Arc::new(described);
    // **A path into the crate's own Rust** (ADR-294 D23, ADR-rust-boundary-1
    // D24): where the described ledger is `crate.contracts` (D25), the first
    // word of each entry is a head a file calls without a `use`, and
    // `pub = false` keeps an entry from dependents, not from its own package
    // (D26), as `project_members_own_rust` reads it.
    if manifest.described_is_own_rust() {
        packages.extend(
            described
                .functions
                .keys()
                .chain(described.types.keys())
                .filter_map(|name| name.split_once("::").map(|(head, _)| head.to_text())),
        );
        for name in described.functions.keys() {
            if let Some(contract) = library.functions.get_mut(name) {
                contract.public = true;
            }
        }
    }
    // What the manifest says is part of each file's key: the described
    // ledger is read, not compiled into this binary (#1976).
    let said = format!("{}{}", manifest.within_std, manifest.described_text()?);
    // **The check reads a dependency in `own` only** (#4564), as a project's
    // does (`project::foreign_library`): a package's type its ledger says
    // copies is not a type `std` copies, and the package lowered its own
    // methods lending it (`a_ledger_copies` reads `library`), so a caller
    // seeing it in `library` handed `Provenance` where `&Provenance` was
    // asked. The inference reads it in `library`, as `modules.nika` does, but
    // for its proofs, which the check takes (#5143).
    let checking_library = library.clone();
    for (name, ledger) in &ledgers {
        nikaia_compiler::ledger_ops::absorb_into(
            &mut library,
            Some(name),
            &Default::default(),
            &ledger,
        );
    }
    let units: Vec<&crate::parser::Parsed> = parsed.iter().collect();
    // **A file's `test` blocks** (#1147, #2082): lowered as functions
    // (`modules_tests_as_functions`) with the list that names them
    // (`modules_test_wrappers`), from the file parsed again. Parsed once,
    // here: the ledger proves that parse and keeps the proof for its
    // lowering (ADR-prover-loops-v1 D17).
    //
    // **The package's tiers as its files read after their own refine**
    // (#4384): what each tested file is refined against, the same for all of
    // them, so computed once for the package, not once per tested file.
    let has_tests: Vec<bool> = parsed
        .iter()
        .map(|unit| nikaia_compiler::modules::modules_test_count(&unit.program.items) > 0)
        .collect();
    let refined = has_tests
        .contains(&true)
        .then(|| crate::text_tiers::beside_fields(&units, BTreeMap::new()));
    let tested: Vec<Option<Result<TestedParse>>> = paths
        .iter()
        .zip(has_tests.iter().zip(&parsed))
        .map(|(path, (has_tests, unit))| {
            let refined = refined.as_ref().filter(|_| *has_tests)?;
            Some(with_tests_as_functions(path, refined, unit))
        })
        .collect();
    let proved_as: Vec<Option<&crate::parser::Parsed>> = tested
        .iter()
        .map(|tests| match tests {
            Some(Ok((again, _, _))) => Some(again),
            _ => None,
        })
        .collect();
    // **A dependency's ledger, kept beside its files** (#3758): where the
    // package writes no book, its inputs (`tools_inputs`) are unchanged and
    // every one of its files comes from the cache, the ledger and the trust
    // it was lowered with are taken from the cache too, and nothing of the
    // package is proved again. Where a file misses, the package's ledger is
    // inferred as before: a file lowered again needs the walk's proofs.
    let ledger_key: Option<String> = match (writes, manifest.path.as_deref().and_then(Path::parent))
    {
        (false, Some(root)) => tools_inputs(root, paths)
            .ok()
            .and_then(|inputs| cache.key("package-ledger-v2", &inputs)),
        _ => None,
    };
    let mut kept_ledger = ledger_key
        .as_deref()
        .and_then(|key| cache.get(Some(key)))
        .and_then(|text| sysroot_cache::sysroot_ledger_read(&text))
        .map(|kept| (kept.ledger, kept.provenance, kept.found));
    let views: Vec<_> = parsed.iter().map(|p| p.view()).collect();
    let (own, inferred, provenance, graphs, names) = loop {
        let from_cache = kept_ledger.is_some();
        let (inferred, provenance, found) = match kept_ledger.take() {
            Some(kept) => kept,
            None => {
                // Each question placed in its file (as `modules`, #2684):
                // the book's rules seeds are read by their file (#3399).
                let files = paths.iter().cloned().zip(texts.iter().cloned()).collect();
                let (inferred, checked) = crate::proofs::with_units(files, || {
                    crate::contracts::infer_package_parallel(
                        &units,
                        &proved_as,
                        &library,
                        &checking_library,
                        &ledgers,
                    )
                });
                timer.lap("ledger");
                // **The package's trust, asked once** (ADR-010 D9, #581): the
                // join over all its files is one answer, and asking it per
                // file reads the package again for each of them. The
                // ledger's pass above is the one the join would run again.
                let provenance =
                    crate::trust::trust_analyse_package_checked(&units, &library, &checked)
                        .provenance;
                drop(checked);
                timer.lap("trust");
                // **What each file's functions are found to return**
                // (ADR-prover-found-facts-v1 D4, #3840), as the ledger's
                // proof found them: a file that calls one is lowered by it.
                let found: Vec<(String, String)> = units
                    .iter()
                    .flat_map(|unit| crate::bounds_found_rows(unit))
                    .collect();
                if let Some(key) = ledger_key.as_deref()
                    && let Some(text) =
                        sysroot_cache::sysroot_ledger_text(&inferred, &provenance, &found)
                {
                    cache.put(Some(key), &text);
                }
                (inferred, provenance, found)
            }
        };
        let mut own = inferred.clone();
        for (name, ledger) in &ledgers {
            nikaia_compiler::ledger_ops::absorb_into(
                &mut own,
                Some(name),
                &Default::default(),
                &ledger,
            );
        }
        // **The package's call graphs, worked out once** (#1279): they are
        // the same for every file, read over all of them against `own`.
        let graphs =
            nikaia_compiler::emit_contracts::emit_contracts_package_graphs(&views, &own, None);
        timer.lap("graphs");
        // **Each file's declarations and the package's tables, by name**
        // (#1909): a file's key reads what its text names of them
        // (`sysroot_named_key`), so a change another file does not name
        // lowers it again no more.
        let names: Option<sysroot_cache::SysrootNames> = cache.compiler.as_ref().map(|compiler| {
            let files: Vec<String> = paths
                .iter()
                .map(|path| {
                    let name = path.file_name().unwrap_or_default();
                    name.to_string_lossy().to_text()
                })
                .collect();
            let mut declared = Vec::new();
            let mut wholes = Vec::new();
            for (text, view) in texts.iter().zip(&views) {
                let (theirs, whole) = sysroot_cache::sysroot_declared(text, view);
                declared.push(theirs);
                wholes.push(whole);
            }
            sysroot_cache::sysroot_names(
                compiler,
                &std::env::var("NIKAIA_LOWER_CACHE_SALT").unwrap_or_default(),
                &format!(
                    "{build:?}{provenance:?}{facts_reusable}{said}{}",
                    denied_key()
                ),
                &files,
                &declared,
                &wholes,
                &own,
                &graphs,
                &beside.fields,
                &beside.fills,
                &beside.calls,
                &found,
            )
        });
        let all_kept = || {
            let names = names.as_ref()?;
            paths
                .iter()
                .zip(texts.iter().zip(&parsed))
                .try_for_each(|(path, (text, unit))| {
                    let name = path.file_name()?.to_string_lossy().to_text();
                    let key =
                        sysroot_cache::sysroot_named_key(names, &name, &keyed_text(text, unit), "");
                    cache.get(Some(&key)).map(|_| ())
                })
        };
        if from_cache && all_kept().is_none() {
            continue;
        }
        // Counted, so that every file is lowered against this one ledger and
        // none against a copy of it.
        break (
            std::sync::Arc::new(own),
            inferred,
            provenance,
            graphs,
            names,
        );
    };
    drop(views);
    timer.lap("names");
    // **What every file check reads alike, made once** (#2685), by the first
    // file the cache does not answer.
    let facts: std::sync::OnceLock<Option<crate::check::PackageFacts>> = std::sync::OnceLock::new();
    // **The package's map seeds, read once** (#4164): what they hold names
    // the package's `pub` items, the same for every file, as the graphs.
    let seeds: std::sync::OnceLock<crate::emit::seeds::Seeds> = std::sync::OnceLock::new();

    // A file's tests and what only they reach are compiled into the
    // compiler (#2082), so nothing of another file's tests is in its key.
    let file_key = |at: usize| -> Option<String> {
        let name = paths[at].file_name()?.to_string_lossy().to_text();
        let names = names.as_ref()?;
        Some(sysroot_cache::sysroot_named_key(
            names,
            &name,
            &keyed_text(&texts[at], &parsed[at]),
            "",
        ))
    };

    // **Each file checked and lowered on its own, on every core** (#667): a
    // file's lowering reads the package (`beside`, `own`, `provenance`) and
    // nothing another file's lowering writes, so the files are independent;
    // the sections still follow `paths`, and the first refusal reported is
    // the first in file order, as it was one file after the other.
    let lower_one = |at: usize| -> (
        Result<(String, bool)>,
        std::time::Duration,
        std::time::Duration,
    ) {
        let started = std::time::Instant::now();
        let (path, unit) = (&paths[at], &parsed[at]);
        let key = file_key(at);
        // **What the file asked of the book, kept beside its lowering**
        // (#2931): taken from the cache it asks nothing, and the book keeps
        // its answers only where they are still there to keep.
        let asked_key = key.as_ref().map(|key| format!("{key}-proofs"));
        let kept = || match writes {
            true => cache
                .get(asked_key.as_deref())
                .is_some_and(|asked| crate::proofs::keep_recorded(&asked)),
            false => true,
        };
        if let Some(rust) = cache.get(key.as_deref()).filter(|_| kept()) {
            return (
                Ok((rust, true)),
                started.elapsed(),
                std::time::Duration::ZERO,
            );
        }
        let beside: Vec<&crate::parser::Parsed> = parsed
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| other)
            .collect();
        // **Checked before it is lowered** (Part III C.1), with the package
        // beside it.
        let package_facts = facts
            .get_or_init(|| crate::check::PackageFacts::of(&units, &own, &checking_library))
            .as_ref();
        // **A file's `test` blocks**, from the parse made before the ledger,
        // where they are functions: the parse the file is lowered from.
        let tests = tested[at].as_ref();
        // **A test that pauses is an `async fn`** (#2316): the package's
        // ledger was drawn before the tests were functions, so theirs are
        // inferred here, against it and `std`, and the list runs a pausing
        // one through `block_on`.
        let with_tests = match tests {
            Some(Ok((again, titles, stem))) => {
                let (ledger, pausing) = with_test_contracts(again, &own, &library, titles.len());
                let wrappers =
                    nikaia_compiler::modules::modules_test_wrappers(titles, stem, &pausing);
                Some((again, ledger, wrappers))
            }
            _ => None,
        };
        // The parse the file is lowered from, its ledger and the list of its
        // tests.
        let (lowers, ledger, wrappers) = match &with_tests {
            Some((again, ledger, wrappers)) => (*again, ledger, wrappers.as_str()),
            None => (unit, &own, ""),
        };
        // The package's index of `own`'s methods, made once with its check
        // facts (#4388), where the file's ledger names the package's
        // functions and no other: a test that pauses adds a function (#4396).
        let own_keys = ledger.functions.len() == own.functions.len();
        let file_facts = own_keys.then_some(package_facts).flatten();
        let check = |of: &crate::parser::Parsed, own: &nikaia_compiler::ty::Ledger, facts| {
            check_tools_file(
                of,
                &beside,
                own,
                &checking_library,
                &packages,
                manifest.within_std,
                facts,
            )
        };
        // **Checked once, as it is lowered**: the emitter reads the facts of
        // this check. Only a file with tests that is refused is checked as it
        // was written too, so that what is said of it is said of a `test`.
        let mut checked = check(lowers, ledger, file_facts);
        let mut of_lowered = true;
        let refuses = |checked: &crate::check::Checked| {
            checked.findings.iter().any(|finding| {
                matches!(
                    finding.severity,
                    nikaia_compiler::check_state::CheckSeverity::Error
                )
            })
        };
        if with_tests.is_some() && refuses(&checked) {
            checked = check(unit, &own, package_facts);
            of_lowered = false;
        }
        let refusals: Vec<&nikaia_compiler::check_state::CheckFinding> = checked
            .findings
            .iter()
            .filter(|finding| {
                matches!(
                    finding.severity,
                    nikaia_compiler::check_state::CheckSeverity::Error
                )
            })
            .collect();
        // **A `sync` promise is checked here too** (#1387): the type check
        // does not say `NK2202`, and without it a `sync` function calling
        // `fs::read_to_string` lowered to an `.await` rustc refused.
        let pauses = crate::ledger_columns::sync_check(unit, &own, &library, &checked.methods);
        if !refusals.is_empty() || !pauses.is_empty() {
            let source = std::fs::read_to_string(path).unwrap_or_default();
            let mut said = String::new();
            if !refusals.is_empty() {
                said.push_str(&every_refusal(path, &source, &refusals));
            }
            said.push_str(&sync_refusals(path, &source, &pauses));
            let refused = Err(anyhow::anyhow!("{said}"));
            return (refused, started.elapsed(), std::time::Duration::ZERO);
        }
        let checking = started.elapsed();
        let facts = (facts_reusable && of_lowered).then_some(checked.facts);
        if let Some(Err(e)) = tests {
            return (
                Err(anyhow::anyhow!("{}: {e}", path.display())),
                started.elapsed(),
                std::time::Duration::ZERO,
            );
        }
        // The package's graphs answer for a file lowered with its tests as
        // functions too: nothing calls a test, so none lies on a cycle.
        let file_graphs = Some(&graphs);
        // The package's map seeds, read by the first file the cache does not
        // answer; a file lowered with its tests adds its own to them.
        let package_seeds = seeds.get_or_init(|| {
            crate::emit::seeds::Seeds::read_with(
                &units,
                &nikaia_compiler::emit_tables::emit_tables_described_maps(&described),
            )
        });
        let tested_seeds = tests.is_some().then(|| package_seeds.with_tests(lowers));
        let file_seeds = Some(tested_seeds.as_ref().unwrap_or(package_seeds));
        let lowered = crate::emit::emit_std_items_against_at(
            lowers,
            &beside,
            ledger,
            &described,
            build,
            provenance,
            facts,
            crate::emit::PackageTables {
                graphs: file_graphs,
                seeds: file_seeds,
                own_methods: file_facts.map(|package| &package.own_methods),
                results: file_facts.map(|package| &package.results),
                sharing: None,
            },
        )
        .map(|lowered| {
            let rust = format!("{}{wrappers}", lowered.rust);
            if writes {
                cache.put(asked_key.as_deref(), &crate::proofs::recorded());
            }
            cache.put(key.as_deref(), &rust);
            (rust, false)
        })
        .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()));
        (lowered, checking, started.elapsed() - checking)
    };
    // The largest first, so no core is left with a long file at the end.
    let mut order: Vec<usize> = (0..paths.len()).collect();
    order.sort_by_key(|at| std::cmp::Reverse(sizes[*at]));
    // On the book's copies, merged after (ADR-270 D4).
    let results = crate::proofs::in_parallel_deep(&order, threads, true, lower_one);
    timer.lap("files");
    // **`--walk`'s files**, a refused file's walks too (ADR-check-walk-v1 D8).
    if crate::proofs::walks_asked() {
        let here = std::env::current_dir().context("finding the working directory")?;
        let walked: Vec<_> = (0..paths.len())
            .map(|at| nikaia_compiler::check_steps::CheckWalked {
                path: nikaia_compiler::check_steps::check_steps_path(&paths[at], &here),
                source: texts[at].clone(),
                units: std::iter::once(&parsed[at])
                    .chain(proved_as[at])
                    .map(crate::proofs::walk_unit)
                    .collect(),
                functions: nikaia_compiler::check_tree::check_tree_functions(
                    &parsed[at].program,
                    &parsed[at].interner,
                ),
            })
            .collect();
        crate::proofs::walks_written(&walked)?;
    }

    // **Every refused file is said, in file order** (#1508): each was checked
    // on its own, and a refusal in one may be what another's follows from (an
    // `NK1171` in a callee makes it read as pausing, and a `sync` caller's
    // `NK2202` in an earlier file was all `lower-std` said).
    let mut texts: Vec<String> = Vec::new();
    let mut refused: Vec<String> = Vec::new();
    for ((path, _), (lowered, checking, emitting)) in paths.iter().zip(&parsed).zip(results) {
        timer.file(&path.to_string_lossy(), checking, emitting);
        match lowered {
            Ok((lowered, was_cached)) => {
                *reused += usize::from(was_cached);
                texts.push(lowered);
            }
            Err(e) => refused.push(format!("{e}")),
        }
    }
    match refused.len() {
        0 => {}
        1 => return Err(anyhow::anyhow!("{}", refused[0])),
        _ => {
            let each: Vec<&str> = refused.iter().map(|said| said.trim_end()).collect();
            return Err(anyhow::anyhow!("{}", each.join("\n")));
        }
    }
    let names: Vec<String> = paths
        .iter()
        .map(|path| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_text()
        })
        .collect();
    let views: Vec<_> = parsed.iter().map(|unit| unit.view()).collect();
    let files = nikaia_compiler::sysroot_package::sysroot_package_assemble(
        &names,
        &texts,
        &views,
        manifest.within_std,
    );
    let files = nikaia_compiler::sysroot_package::sysroot_package_with_dependencies(
        &files, &theirs, &elsewhere,
    )
    .ok_or_else(|| anyhow::anyhow!("the package has no lowered files, so no index"))?;
    timer.lap("assemble");
    timer.report();
    let proofs = None;
    Ok((Package { files, proofs }, inferred))
}

/// A file's text as the key of its lowering reads it: with the calls its
/// grammars are copied for (#3583), which stand in any file of the package
/// and whose types the key then follows to their declarations.
fn keyed_text(text: &str, unit: &crate::parser::Parsed) -> String {
    let calls = unit.typed_calls();
    match calls.is_empty() {
        true => text.to_text(),
        false => format!("{text}\n{calls}"),
    }
}

/// A file parsed with its `test` blocks as functions, their titles and the
/// stem of the list that names them.
type TestedParse = (crate::parser::Parsed, Vec<String>, String);

/// The file at `path` parsed again with its `test` blocks as functions, and
/// the text of the list that names them, which `nikaia test --std` runs
/// (#2082): compiled into the compiler, no `#[cfg(test)]`. Refined against
/// `refined`, the package's tiers read from its files once refined, and
/// completed against `was`, the file's first parse (#3583).
fn with_tests_as_functions(
    path: &Path,
    refined: &nikaia_compiler::text_tiers_write::TierBeside,
    was: &crate::parser::Parsed,
) -> Result<TestedParse> {
    let source = std::fs::read_to_string(path)?;
    let mut again = crate::parser::parse_unrefined(&source).map_err(|e| anyhow::anyhow!("{e}"))?;
    crate::parser::complete_again(&mut again, was).map_err(|e| anyhow::anyhow!("{e}"))?;
    crate::text_tiers::refine_with(&mut again, refined);
    let interner = &again.interner;
    let found = nikaia_compiler::modules::modules_tests_as_functions(
        &mut again.program.items,
        &source,
        0,
        false,
        &mut |text| interner.intern_string(text),
    );
    let titles: Vec<String> = found.into_iter().map(|(title, _)| title).collect();
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_text();
    Ok((again, titles, stem))
}

/// `own` with an entry for each of the `count` test functions of `again`
/// (`modules_tests_as_functions`) that pauses, which is what makes the emitter
/// write it as an `async fn`, and whether each pauses (#2316): its calls
/// against `own` and `library`, as a `sync` promise would check them.
pub(crate) fn with_test_contracts(
    again: &crate::parser::Parsed,
    own: &std::sync::Arc<nikaia_compiler::ty::Ledger>,
    library: &nikaia_compiler::ty::Ledger,
    count: usize,
) -> (std::sync::Arc<nikaia_compiler::ty::Ledger>, Vec<bool>) {
    let names: Vec<String> = (0..count as i64)
        .map(nikaia_compiler::modules::test_function)
        .collect();
    let pausing = nikaia_compiler::sync::unit_pausing(
        &again.program,
        &again.interner,
        &mut |name: &str| again.unaliased(name),
        &mut |expr: &crate::ast::Expr| crate::emit::literal_expressions(again, expr),
        own,
        library,
        &names,
    );
    // Copied by the first test that pauses, and shared where none does.
    let mut ledger = std::sync::Arc::clone(own);
    for (name, pauses) in names.into_iter().zip(&pausing) {
        if *pauses {
            std::sync::Arc::make_mut(&mut ledger)
                .functions
                .insert(name, nikaia_compiler::ty::FnContract::empty());
        }
    }
    (ledger, pausing)
}

/// **A package as `lower-std` writes it** (#667 step 4): the index
/// (`lowered.rs`: the preamble, one `mod` per file, the façades) and one
/// generated file per `.nika` under `lowered/`, each as a path below the
/// package's directory with its text. Sorted by file, so the layout is the
/// same on every run.
///
/// **And the package's `nikaia.proofs`** (#2931, ADR-270 D4): the book its
/// lowering read and asked, where it opened one; two packages are the same
/// by their files.
#[derive(Debug, Clone)]
pub struct Package {
    files: Vec<(String, String)>,
    proofs: Option<crate::proofs::Book>,
}

impl PartialEq for Package {
    fn eq(&self, other: &Package) -> bool {
        self.files == other.files
    }
}

impl Eq for Package {}

/// The package's files as `sysroot_cache.nika` reads and writes them.
impl Package {
    /// The generated files: path below the package's directory, and text.
    pub fn files(&self) -> &[(String, String)] {
        &self.files
    }

    /// What is committed in `dir` (`sysroot_committed`).
    pub fn committed(dir: &Path) -> Package {
        Package {
            files: block_on(sysroot_cache::sysroot_committed(dir)),
            proofs: None,
        }
    }

    /// The package as one text (`sysroot_inlined`).
    pub fn inlined(&self) -> String {
        sysroot_cache::sysroot_inlined(&self.files)
    }

    /// Whether any file holds `needle`.
    pub fn contains(&self, needle: &str) -> bool {
        sysroot_cache::sysroot_contains(&self.files, needle)
    }

    /// The paths below `dir` that differ from what is committed there
    /// (`sysroot_drift`), and its book where it does not hold the one this
    /// lowering would write (`sysroot_proofs_drift`, #2931).
    pub fn drift(&self, dir: &Path) -> Vec<String> {
        let mut drifted = block_on(sysroot_cache::sysroot_drift(&self.files, dir));
        if let Some(book) = &self.proofs {
            drifted.extend(block_on(sysroot_cache::sysroot_proofs_drift(book, dir)));
        }
        drifted
    }

    /// The book its lowering read and asked, where it opened one (#2931).
    pub fn proofs(&self) -> Option<&crate::proofs::Book> {
        self.proofs.as_ref()
    }

    fn pack(&self) -> String {
        sysroot_cache::sysroot_pack(&self.files)
    }

    fn unpack(packed: &str) -> Option<Package> {
        sysroot_cache::sysroot_unpack(packed).map(|files| Package {
            files,
            proofs: None,
        })
    }
}

impl std::fmt::Display for Package {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.files
            .iter()
            .try_for_each(|(name, text)| write!(out, "// --- {name} ---\n{text}"))
    }
}

/// **`work` for each of `order`, on every core, the answers in index order**
/// (#667): `order` says which index is started first and nothing else. The
/// threads are `threads`, else `NIKAIA_LOWER_THREADS` where it is set, else
/// one per core; at one, the work runs on the calling thread.
pub(crate) fn in_parallel<T: Send>(
    order: &[usize],
    threads: Option<usize>,
    work: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    in_parallel_deep(order, threads, false, work)
}

/// **[`in_parallel`], where one worker may run on a thread of the big stack
/// too** (`deep`): the emitter takes 8 KB a level of a method chain, and the
/// main thread's 8 MB ends at about 950 links (`check_deep_nesting`), so a
/// lowering asks for it. A check does not: its work on a thread of its own
/// allocates on one thread and frees on another, 4 to 6 % more instructions
/// on `check --bounds` (`check.gate`, `check.chain` of `perf.baseline`).
pub(crate) fn in_parallel_deep<T: Send>(
    order: &[usize],
    threads: Option<usize>,
    deep: bool,
    work: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    // The checker and the emitter recurse as deep as the code they walk.
    const STACK: usize = 256 << 20;
    let threads = threads
        .or_else(|| {
            std::env::var("NIKAIA_LOWER_THREADS")
                .ok()
                .and_then(|n| n.parse::<usize>().ok())
        })
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
        .clamp(1, order.len().max(1));
    let mut done: Vec<(usize, T)> = match threads {
        1 if !deep => order.iter().map(|at| (*at, work(*at))).collect(),
        // One worker of a lowering still runs on a thread of its own, the
        // same depth the other workers get.
        1 => std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, || order.iter().map(|at| (*at, work(*at))).collect())
                .expect("a thread to lower on")
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        }),
        _ => {
            let next = std::sync::atomic::AtomicUsize::new(0);
            let take = || {
                let mut mine = Vec::new();
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(at) = order.get(n) else {
                        return mine;
                    };
                    mine.push((*at, work(*at)));
                }
            };
            let take = &take;
            std::thread::scope(|scope| {
                let workers: Vec<_> = (1..=threads)
                    .map(|worker| {
                        std::thread::Builder::new()
                            .stack_size(STACK)
                            .spawn_scoped(scope, move || {
                                crate::proofs::as_worker(worker as i64);
                                take()
                            })
                            .expect("a thread to lower on")
                    })
                    .collect();
                workers
                    .into_iter()
                    .flat_map(|worker| {
                        worker
                            .join()
                            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
                    })
                    .collect()
            })
        }
    };
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, answer)| answer).collect()
}

/// Where `lower_std_module`'s result is committed: beside the source, same stem.
pub fn lowered_path(nika: &Path) -> PathBuf {
    nika.with_extension("rs")
}

/// Where [`lower_compiler`]'s result is committed: in the directory, beside the
/// sources it is lowered from.
pub fn tools_lowered_path(dir: &Path) -> PathBuf {
    dir.join(TOOLS_PACKAGE)
}

/// Whether the sysroot holds this toolchain package; refused where it does
/// and the package says nothing of itself (#1976).
fn stands(package: &Path) -> Result<bool> {
    if package.is_dir() && !package.join(TOOLS_MANIFEST).is_file() {
        anyhow::bail!(
            "{}: a toolchain package has no {TOOLS_MANIFEST}",
            package.display()
        );
    }
    Ok(package.is_dir())
}

/// The walks of this run are kept, and taken, as this compiler's own walker's,
/// where `sysroot` holds the walker it was built from (`walker_digest.nika`,
/// ADR-prover-loops-v1 D19, #4715).
fn walk_as_ours(sysroot: &Sysroot) {
    let named = block_on(nikaia_compiler::walker_digest::walker_named(
        &Crates(sysroot.root().to_path_buf()),
        &Layout::user_cache_dir().join("walker"),
        &Host,
        env!("NIKAIA_SOURCES"),
        nikaia_compiler::LOWERED_DIGEST,
        env!("NIKAIA_RUSTC_VERSION"),
        include_str!("../../../Cargo.lock"),
    ));
    if let Some(walker) = named {
        crate::bounds::walk_as(walker);
    }
}

/// Re-lower every Nikaia module in the sysroot's `std`, writing the `.rs` beside
/// the `.nika`. Returns the files that changed.
///
/// This is the release step, and the *only* thing that runs it is the `nikaia`
/// **binary** (`nikaia lower-std`). A from-source install may use it; a binary
/// install never has to, because the `.rs` is committed. What must not happen
/// again is `nikaia-std` linking the compiler as a library to do this, which is
/// what built the compiler a second time inside every project's `target/`.
pub fn lower_std(sysroot: &Sysroot) -> Result<Vec<PathBuf>> {
    let mut changed = Vec::new();
    let mut lowered: Vec<(PathBuf, String)> = Vec::new();
    // **Which walker this compiler holds, read before anything is written**
    // (ADR-prover-loops-v1 D19, #4715): the walks an earlier pass kept.
    walk_as_ours(sysroot);
    let cache = LoweredBefore::open();
    for nika in sysroot.std_modules()? {
        let key = cache.key("module", std::slice::from_ref(&nika));
        let rust = match cache.get(key.as_deref()) {
            Some(rust) => rust,
            None => {
                let rust = lower_std_module(&nika)?;
                cache.put(key.as_deref(), &rust);
                rust
            }
        };
        lowered.push((lowered_path(&nika), rust));
    }
    // **The packages, each lowered alone** (#723): the compiler's, the one
    // every program runs and `crates/nikaia`'s (ADR-294 D23); none sees the
    // others' names. Each says what it is in its manifest (#1976), read as a
    // project's is.
    for package in sysroot.toolchain_packages() {
        if !stands(&package)? {
            continue;
        }
        // **Keyed per file** (#667): see `lower_package`.
        let paths = tools_sources(&package)?;
        // **Nothing changed**: the whole package is one entry, so a run that
        // changes nothing reads no file twice and checks nothing.
        let whole = cache.key("tools-modules", &tools_inputs(&package, &paths)?);
        let rust = match cache
            .get(whole.as_deref())
            .as_deref()
            .and_then(Package::unpack)
        {
            Some(rust) => {
                eprintln!("lower-std: {}: unchanged", package.display());
                rust
            }
            None => {
                let mut reused = 0;
                let (rust, ledger) = lower_package(
                    &paths,
                    &ToolsManifest::of(&package)?,
                    tools_build(),
                    None,
                    &cache,
                    &mut reused,
                    true,
                )?;
                // **Its book, as this lowering asked it** (#2931, ADR-270
                // D21): written where it changed; a hit above asked nothing
                // and writes nothing.
                crate::project::write_proofs(&package, rust.proofs(), false, false)?;
                eprintln!(
                    "lower-std: {}: {reused} of {} files from the cache",
                    package.display(),
                    paths.len()
                );
                // Under the key of the book as written, which the next run
                // reads.
                let inputs = tools_inputs(&package, &paths)?;
                let whole = cache.key("tools-modules", &inputs);
                cache.put(whole.as_deref(), &rust.pack());
                // **Its ledger, for a later package that reads it as lowered
                // elsewhere** (#4261, ADR-toolchain-package-reach-v1 D2): the
                // same manifest, sources, book (as written) and build that
                // `lowered_elsewhere_ledger` infers it from, under the key it
                // reads, so the package is not inferred again as a dependency.
                let elsewhere = cache.key("lowered-elsewhere-ledger-v1", &inputs);
                keep_lowered_elsewhere_ledger(&cache, elsewhere.as_deref(), &ledger);
                rust
            }
        };
        let kept: Vec<String> = rust.files.iter().map(|(name, _)| name.clone()).collect();
        for stale in sysroot_cache::sysroot_stale(&package, &kept) {
            let _ = std::fs::remove_file(package.join(&stale));
            changed.push(package.join(stale));
        }
        let _ = std::fs::remove_file(package.join("package.rs"));
        std::fs::create_dir_all(package.join(TOOLS_FILES))
            .with_context(|| format!("creating {}", package.join(TOOLS_FILES).display()))?;
        for (name, text) in rust.files {
            lowered.push((package.join(name), text));
        }
    }
    for (rs, rust) in lowered {
        let current = std::fs::read_to_string(&rs).ok();
        if current.as_deref() != Some(rust.as_str()) {
            // A dependency's files stand in a directory of their own (#1163).
            if let Some(dir) = rs.parent() {
                std::fs::create_dir_all(dir)
                    .with_context(|| format!("creating {}", dir.display()))?;
            }
            std::fs::write(&rs, &rust).with_context(|| format!("writing {}", rs.display()))?;
            changed.push(rs);
        }
    }
    // A bundle started ahead and never asked for ends with the run.
    crate::comptime_run::ahead_ended();
    Ok(changed)
}

/// **`nikaia lower-std --tree`** (ADR-check-tree-v1 D8): the syntax tree of the
/// compiler's package written into `folder` (`check_tree_package`).
pub fn tree_std(sysroot: &Sysroot, folder: &str) -> Result<()> {
    let here = std::env::current_dir().context("finding the working directory")?;
    let host = TreeHost {
        folder,
        failed: std::cell::RefCell::new(None),
    };
    block_on(nikaia_compiler::check_tree_files::check_tree_package(
        &sysroot.tools_dir(),
        &here,
        &host,
    ))
    .map_err(|error| {
        host.failed
            .take()
            .unwrap_or_else(|| anyhow::anyhow!("{error}"))
    })
}

/// What `check_tree_package` needs of Rust: the folder, one file read, no
/// choice (ADR-platform-layer-v1 D2), and the parser.
struct TreeHost<'a> {
    folder: &'a str,
    /// The error of a step below, as it was thrown.
    failed: std::cell::RefCell<Option<anyhow::Error>>,
}

impl TreeHost<'_> {
    fn held<T>(&self, result: Result<T>) -> std::result::Result<T, Box<dyn std::error::Error>> {
        result.map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }
}

impl nikaia_compiler::check_tree_files::CheckTreeHost for TreeHost<'_> {
    fn tree_folder(&self) -> std::result::Result<nikaia_std::fs::Root, Box<dyn std::error::Error>> {
        self.held(crate::proofs::folder_made(self.folder, "the syntax tree"))
    }

    fn tree_source(
        &self,
        file: &Path,
    ) -> std::result::Result<nikaia_std::block::Text, Box<dyn std::error::Error>> {
        self.held(
            std::fs::read_to_string(file)
                .map(Into::into)
                .with_context(|| format!("reading {}", file.display())),
        )
    }

    fn tree_of(
        &self,
        path: &str,
        source: &str,
    ) -> std::result::Result<Vec<u8>, Box<dyn std::error::Error>> {
        self.held(crate::modules::tree_alone(path, source))
    }
}

/// **`nikaia lower-std --walk`** (ADR-check-walk-v1 D8): everything
/// [`lower_std`] checks and lowers, with the walks over the compiler's package
/// written into `folder`; no cache is read or kept and no other file written. The
/// first refusal is the one `lower-std` says, and the package is walked
/// though `std`'s own modules are refused.
pub fn walk_std(sysroot: &Sysroot, folder: &str) -> Result<()> {
    UNKEPT.store(true, std::sync::atomic::Ordering::Relaxed);
    let modules = sysroot.std_modules().and_then(|modules| {
        modules
            .iter()
            .try_for_each(|nika| lower_std_module(nika).map(|_| ()))
    });
    let lower = |package: &Path, known: Option<&std::sync::Arc<nikaia_compiler::ty::Ledger>>| {
        if !stands(package)? {
            return Ok(None);
        }
        let mut manifest = ToolsManifest::of(package)?;
        for dependency in &mut manifest.dependencies {
            if dependency.lowered.is_some() {
                dependency.ledger = known.cloned();
            }
        }
        lower_package(
            &tools_sources(package)?,
            &manifest,
            tools_build(),
            None,
            &LoweredBefore::none(),
            &mut 0,
            true,
        )
        .map(|(_, ledger)| Some(std::sync::Arc::new(ledger)))
    };
    let tools = sysroot.tools_dir();
    let walked = crate::proofs::with_walks(Some(folder), || {
        let walked = lower(&tools, None);
        crate::proofs::walks_indexed().map(|()| walked)
    })??;
    modules?;
    let ledger = walked?;
    for package in sysroot.toolchain_packages() {
        if package != tools {
            lower(&package, ledger.as_ref())?;
        }
    }
    crate::comptime_run::ahead_ended();
    Ok(())
}

/// **What `lower-std` wrote before, by everything it read to write it**
/// (#667): the same compiler lowering the same sources writes the same bytes,
/// so a second run with nothing changed takes the answer from the user cache
/// instead of five minutes.
///
/// The key is the compiler's own bytes - its lowering and `std`'s ledger are
/// compiled into it - and the name and text of every file read, in order: a
/// package's manifest and the described ledger it names among them (#1976). Each entry is a directory of the cache's
/// `lower-std/`, so `cache::prune` keeps that from piling up.
/// Failure here is never a failed lowering: no key or an unreadable entry
/// lowers again, and an entry that cannot be written is not written.
struct LoweredBefore {
    root: PathBuf,
    compiler: Option<String>,
}

impl LoweredBefore {
    /// No cache: nothing is read and nothing is written.
    fn none() -> LoweredBefore {
        LoweredBefore {
            root: PathBuf::new(),
            compiler: None,
        }
    }

    /// **Which compiler wrote an entry** (#667, #801, #1610): the fingerprint of
    /// the compiler's sources, `.nika` files, `std` ledgers, rustc and `Cargo.lock`
    /// (`build.rs`) with the digest of the lowered set compiled in
    /// ([`crate::compiler_identity`]), not the binary's bytes. A rebuild of the same sources, in any
    /// checkout, keeps every entry; a change to the lowering misses once. `NIKAIA_LOWER_CACHE_SALT` in the environment
    /// separates entries by hand while a lowering is being worked on.
    fn open() -> LoweredBefore {
        LoweredBefore {
            root: Layout::user_cache_dir().join("lower-std"),
            compiler: Some(format!(
                "{}{}{}",
                crate::compiler_identity(),
                std::env::var("NIKAIA_LOWER_CACHE_SALT").unwrap_or_default(),
                denied_key()
            )),
        }
    }

    /// The key for lowering `files` as `what` (`sysroot_lowered_key`).
    fn key(&self, what: &str, files: &[PathBuf]) -> Option<String> {
        block_on(sysroot_cache::sysroot_lowered_key(
            self.compiler.as_deref(),
            what,
            files,
            &Host,
        ))
    }

    fn get(&self, key: Option<&str>) -> Option<String> {
        block_on(sysroot_cache::sysroot_lowered_get(
            &self.root,
            self.compiler.is_some(),
            key,
            &Host,
        ))
    }

    fn put(&self, key: Option<&str>, rust: &str) {
        block_on(sysroot_cache::sysroot_lowered_put(
            &self.root,
            self.compiler.is_some(),
            key,
            rust,
            &Host,
        ))
    }
}

/// Whether this run neither reads nor writes what [`kept_get`] and
/// [`kept_put`] hold ([`walk_std`], ADR-check-walk-v1 D8).
static UNKEPT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// **A text the user cache holds under `root` by `key`**, marked as used
/// (`sysroot_lowered_get`): a file's walk kept across compilers of one walk
/// version (ADR-prover-loops-v1 D19, `bounds::proven_for_lowering`).
pub(crate) fn kept_get(root: &std::path::Path, key: &str) -> Option<String> {
    if UNKEPT.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    block_on(sysroot_cache::sysroot_lowered_get(
        root,
        true,
        Some(key),
        &Host,
    ))
}

/// Keeps `text` under `root` by `key`, whole or not at all
/// (`sysroot_lowered_put`).
pub(crate) fn kept_put(root: &std::path::Path, key: &str, text: &str) {
    if UNKEPT.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    block_on(sysroot_cache::sysroot_lowered_put(
        root,
        true,
        Some(key),
        text,
        &Host,
    ))
}

/// **What `sysroot_cache.nika` asks of the compiler**: SHA-256, the user
/// cache's marks, a name no other writer takes, and `rustc`.
struct Host;

impl sysroot_cache::SysrootHost for Host {
    fn use_entry(&self, entry: &Path) {
        cache::use_entry(entry)
    }

    fn unique_beside(&self, path: &Path) -> PathBuf {
        crate::comptime_run::unique_beside(path)
    }

    // ADR-platform-layer-v1 D2 (#3240): one copy and one time set, no choice.
    fn copy_kept(&self, from: &Path, to: &Path) -> bool {
        let copied = std::fs::copy(from, to).and_then(|_| {
            let modified = std::fs::metadata(from)?.modified()?;
            std::fs::File::options()
                .write(true)
                .open(to)?
                .set_modified(modified)
        });
        copied.is_ok()
    }

    fn rustc_cpus(
        &self,
        triple: &str,
        more: &[String],
    ) -> std::result::Result<String, Box<dyn std::error::Error>> {
        let more: Vec<&str> = more.iter().map(String::as_str).collect();
        rustc_cpus(triple, &more).map_err(|e| format!("{e:#}").into())
    }
}

/// The sysroot, which is the repository's `crates/`, for `walker_digest.nika`
/// (#4715).
struct Crates(PathBuf);

// ADR-platform-layer-v1 D2 (#4715): one directory and one file read, no choice.
impl nikaia_compiler::walker_digest::WalkerHost for Crates {
    fn entries(&self, within: &str) -> Vec<(String, bool)> {
        let read = std::fs::read_dir(self.0.join(within));
        read.into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                Some((name.into(), entry.path().is_dir()))
            })
            .collect()
    }

    fn text(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(path))
            .ok()
            .map(String::from)
    }
}

/// A listing of `sysroot_cache.nika`, its failure said with what was read.
fn listed(
    found: std::result::Result<Vec<PathBuf>, nikaia_std::error::Thrown<nikaia_std::io::IoError>>,
    what: impl FnOnce() -> String,
) -> Result<Vec<PathBuf>> {
    found.map_err(|e| anyhow::anyhow!("{e}")).with_context(what)
}

/// **A cached lowering of `std` was checked with warnings let through, or
/// denied** (#4269): an entry made without `--deny-warnings` never checked
/// what that switch refuses, so the two are kept apart.
fn denied_key() -> &'static str {
    if nikaia_compiler::project_check::project_check_denying() {
        " deny-warnings"
    } else {
        ""
    }
}
