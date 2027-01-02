//! A project build: `nikaia.toml` becomes a `Cargo.toml`, and `cargo` runs it.
//!
//! [ADR-002](../../../docs/specification/adr/adr-002.md) D1. Dependency
//! resolution and linking are solved problems, and a language that cannot reach
//! crates.io starts with no ecosystem - so the toolchain does not resolve
//! versions, does not link, and does not own a build graph. It translates a
//! manifest, hands the result to Cargo, and intercepts the one step Cargo
//! cannot do: turning a `.nika` file into something `rustc` accepts.
//!
//! The interception is `RUSTC_WORKSPACE_WRAPPER`, and the choice of *that*
//! variable rather than `RUSTC_WRAPPER` is the load-bearing part. It is applied
//! to **workspace members only**, so a crate from crates.io is compiled by the
//! real `rustc` with nothing in between - which is what makes "native Rust
//! dependencies pass through unchanged" true of the compilation and not only of
//! the manifest.
//!
//! What is generic about all this lives in
//! [`orchestrator::project`] ([ADR-003](../../../docs/specification/adr/adr-003.md)
//! D2): rendering a manifest, running `cargo`, splitting a `rustc` command
//! line. What is here is Nikaia's half - which file is the entry, which
//! switches were chosen, and what the lowering does.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use nikaia_compiler::project_batch;
use nikaia_compiler::project_check;
use nikaia_compiler::project_drive::{self, ProjectDriveRefusal};
use nikaia_compiler::project_lower;
use nikaia_compiler::project_members::{
    self, ProjectMembersForeignHost, ProjectMembersHost, ProjectMembersManifest,
    ProjectMembersMember, ProjectMembersRefusal, project_members_canonical as canonical,
};
use nikaia_compiler::project_settings::{self, ProjectSettingsRefusal, ProjectWords};
use nikaia_compiler::project_test_runs;
use nikaia_compiler::project_tests::{self, ProjectTestsOutcome as Outcome};
pub use nikaia_compiler::project_tests::{OutputTest, ProgramTest};
use nikaia_compiler::project_write::{self, ProjectWriteRefusal};
use nikaia_std::rt::exec::block_on;

use anyhow::{Context, Result, anyhow};
use orchestrator::cache::{Artifacts, Cache, Choices, Layout, Lockfile};
use orchestrator::project::{
    CargoProject, CrateKind, Invocation, Package, Profile, Workspace, record_extra_dependencies,
    toolchain_can_build_for, toolchain_is_new_enough_as, write_if_changed,
};

use crate::check::{self};
use crate::emit::Build;
use crate::manifest::{Dependency, Manifest};
use crate::sysroot::{Codegen, Sysroot};
use crate::{assets, diagnostics, modules, refuse, refused};
use nikaia_compiler::ty::Ledger;

/// The extension a Nikaia source carries, and therefore the argument the
/// wrapper is looking for in a `rustc` command line.
pub const EXTENSION: &str = "nika";

/// The entry point of a project, relative to its root (Part III 13.1).
pub const ENTRY: &str = "src/main.nika";

/// Set on the wrapper's own process, and the only thing that tells it apart
/// from an ordinary run: Cargo owns the wrapper's argument list, so there is no
/// flag or subcommand available to say which mode this is.
pub const WRAPPER_MARKER: &str = "NIKAIA_RUSTC_WRAPPER";

/// The roots of the packages the entry depends on, for the wrapper, which
/// lowers each at `unproved-checks = "allow"` (Part III, `unproved-checks`).
const DEPENDENCIES_VAR: &str = "NIKAIA_DEPENDENCIES";
// The switches' variables (`TARGET_VAR` .. `CPU_VAR`) are
// `project_settings.nika`'s, which writes and reads them.

/// A file the wrapper appends one line to per `rustc` it is handed: the crate
/// Cargo named, and whether this compiler lowered it or passed it through.
///
/// It exists because D1's central claim is otherwise invisible. A crate from
/// crates.io compiled by the real `rustc` and one passed *through* this wrapper
/// to the real `rustc` produce identical output, so "dependencies are untouched"
/// cannot be checked by looking at what was built - only by asking what was
/// asked for. Off unless the variable is set.
pub const TRACE_VAR: &str = "NIKAIA_WRAPPER_TRACE";

/// The build switches, resolved: flag over manifest over built-in default.
///
/// One value threaded through rather than three fields re-read at each use.
/// Every setting is kept both as the word that named it and as the parsed
/// thing, because the cache key and the diagnostics want the word (ADR-021 D5
/// hashes what was asked for) and the emitter wants the value.
#[derive(Debug, Clone)]
pub struct Settings {
    pub build: Build,
    /// The words (`project_settings.nika`, P1).
    pub words: ProjectWords,
}

/// A build setting's word refused, as the error it was before the move (P1).
fn refusal(thrown: nikaia_std::error::Thrown<ProjectSettingsRefusal>) -> anyhow::Error {
    let ProjectSettingsRefusal::Refused(why) = thrown.split().0;
    anyhow!(why)
}

/// A build setting's word refused as a statement about the build
/// (`refuse!`, as `--cpu` was before the move).
fn refused(thrown: nikaia_std::error::Thrown<ProjectSettingsRefusal>) -> anyhow::Error {
    let ProjectSettingsRefusal::Refused(why) = thrown.split().0;
    crate::diagnostics::refuse(why)
}

/// What `project_settings.nika` asks of the compiler: the environment,
/// what `native` is on this machine, a hash and a hard link.
pub(crate) struct SettingsHost;

impl project_settings::ProjectSettingsHost for SettingsHost {
    fn env_var(&self, name: &str) -> Option<String> {
        std::env::var(name).ok().map(String::from)
    }

    fn native_cpu(&self, triple: &str) -> std::result::Result<String, Box<dyn std::error::Error>> {
        crate::sysroot::native_cpu(triple).map_err(|e| format!("{e:#}").into())
    }

    fn hard_link(&self, from: &Path, to: &Path) -> bool {
        std::fs::hard_link(from, to).is_ok()
    }

    fn unique_beside(&self, path: &Path) -> PathBuf {
        crate::comptime_run::unique_beside(path)
    }
}

/// `--checks`'s words to what they decide
/// ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md) D15):
/// `project_settings::proven_checks`, its refusal as an error.
pub fn proven_checks(
    words: &str,
) -> Result<(crate::bounds::BoundsChecks, crate::bounds::OverflowChecks)> {
    project_settings::proven_checks(words).map_err(refusal)
}

/// `--optimization`'s words, checked
/// ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md) D1, D15):
/// `project_settings::optimizations`, its refusal as an error.
pub fn optimizations(words: &str) -> Result<()> {
    project_settings::optimizations(words).map_err(refusal)
}

pub use project_settings::{prove_through_loops, skip_free_at_exit};

/// `root` kept for the life of the process, once per distinct text: `Build`
/// is `Copy`, and a build names few of them ([`Settings::rooted_at`]).
pub(crate) fn kept_root(root: &str) -> &'static str {
    static ROOTS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut roots = ROOTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(known) = roots.iter().find(|known| **known == root) {
        return known;
    }
    let kept: &'static str = Box::leak(Box::<str>::from(root));
    roots.push(kept);
    kept
}

impl Settings {
    /// **The word `std`'s compiled cache keys on**: the re-entrancy check's,
    /// and `+task-view` where the program keeps a view of its tasks
    /// (ADR-tasks-view-v1 D1), which builds `std` with its records.
    pub fn std_features(&self) -> std::string::String {
        match self.build.task_view.is_on() {
            true => std::format!("{}+task-view", self.words.reentrancy_check),
            false => std::format!("{}", self.words.reentrancy_check),
        }
    }

    /// Whether this build makes a library C calls (ADR-284 D4).
    pub fn library(&self) -> bool {
        self.words.artifact == "c-library"
    }

    /// The target whose library exports only the entry points that touch
    /// memory (ADR-284 D36), where this build makes one.
    pub fn memory_only(&self) -> Option<String> {
        (self.library() && self.build.target.exports_only_memory())
            .then(|| self.build.target.triple().to_text())
    }

    /// Resolve every switch before anything is read, so a mistyped one fails on
    /// its own account rather than after a compile (ADR-037 D5).
    pub fn resolve(manifest: &Manifest, target: Option<&str>) -> Result<Settings> {
        Settings::of(
            project_settings::project_settings_resolve(
                &mut |key, default| manifest.setting(key, default).to_text(),
                manifest.package_name(),
                target,
                crate::emit::default_target().name(),
            )
            .map_err(|e| anyhow!("{e}"))?,
        )
        .map(|mut settings| {
            // The application's `[allow]` (ADR-raw-sinks-1 D4, D5).
            settings.words.allow = manifest.file().allow.clone();
            // The program's own `[trust]` (ADR-trust-v1 D3): the std ledger
            // every analysis of this process reads follows it.
            settings.words.trust = manifest.file().trust.clone();
            crate::build_state::program_trust(&settings.words.trust);
            // The program's own `[races]` (ADR-races-v1 D7): what the check
            // of every unit of this process refuses, warns of or lets pass.
            settings.words.races = manifest.file().races.clone();
            crate::build_state::program_races(&settings.words.races);
            settings
        })
    }

    /// The parsed values beside the checked `words`: the symbol prefix, the
    /// target's words and the optimizations, in that order, after the words
    /// `project_settings` checked.
    fn of(words: ProjectWords) -> Result<Settings> {
        crate::build_state::environment_untrusted(words.environment == "untrusted");
        crate::build_state::program_trust(&words.trust);
        crate::build_state::program_races(&words.races);
        project_settings::symbol_prefix(&words.symbol_prefix).map_err(refusal)?;
        let mut build = Build::parse(&words.target, &words.reentrancy_check)?;
        // The build's target narrows the std ledger's `sync = true` where an
        // entry names it in `pauses-on` (ADR-blocking-calls-v1 D4).
        crate::build_state::build_target(&build.target.name());
        build.task_view = crate::emit::TaskView::parse(&words.task_view)
            .map_err(|thrown| refused!("{thrown}"))?;
        optimizations(&words.optimization)?;
        (build.bounds, build.overflow) = proven_checks(&words.proven_checks)?;
        build.skip_free_at_exit = skip_free_at_exit(&words.optimization);
        build.prove_through_loops = prove_through_loops(&words.optimization);
        build.called_from_c = words.artifact == "c-library";
        build.offered_to_rust = words.artifact == "rust-library";
        build.kani = words.kani;
        Ok(Settings { build, words })
    }

    /// **The command line's `--optimization` over the manifest's**
    /// ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md) D1). Nothing a
    /// program means depends on it, so a single build may say it, as it may
    /// say `--target`.
    /// **The command line's `--refuted-claims` over the manifest's**
    /// ([ADR-contracts-v1](../../docs/specification/adr/adr-contracts-v1.md) D7): a single build
    /// may let through a claim a newer prover refutes, as it may name another
    /// target.
    /// **The command line's `--unproved-claims` over the manifest's**
    /// ([ADR-contracts-v1](../../docs/specification/adr/adr-contracts-v1.md) D30), the same way.
    pub fn refutations(&mut self, refuted: Option<&str>, unproved: Option<&str>) -> Result<()> {
        (self.words.refuted_claims, self.words.unproved_claims) =
            project_settings::project_settings_refutations(&self.words, refuted, unproved)
                .map_err(refusal)?;
        Ok(())
    }

    /// **The command line's `--unproved-checks` over the manifest's**
    /// ([ADR-prover-refusals-v1](../../../docs/specification/adr/adr-prover-refusals-v1.md) D5).
    pub fn checks(&mut self, unproved: Option<&str>) -> Result<()> {
        self.words.unproved_checks =
            project_settings::project_settings_unproved_checks(&self.words, unproved)
                .map_err(refusal)?;
        Ok(())
    }

    /// **`--kani`** (#2721): the lowering writes the crate `cargo kani`
    /// checks. The programs `nikaia test` builds are asked for it too.
    pub fn kani(&mut self, kani: bool) {
        if kani {
            self.words.kani = true;
            self.build.kani = true;
            KANI_ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// **The command line's `--environment` over the manifest's**
    /// (ADR-397 D4). The std ledger every analysis of this process reads
    /// follows it.
    pub fn environment(&mut self, environment: Option<&str>) -> Result<()> {
        self.words.environment =
            project_settings::project_settings_environment(&self.words, environment)
                .map_err(refusal)?;
        crate::build_state::environment_untrusted(self.words.environment == "untrusted");
        Ok(())
    }

    /// **The command line's `--raw-sinks` over the manifest's, and each
    /// `--allow` after the manifest's `[allow]`** (ADR-raw-sinks-1 D3-D5).
    pub fn sinks(&mut self, raw_sinks: Option<&str>, allow: &[String]) -> Result<()> {
        self.words.raw_sinks = project_settings::project_settings_raw_sinks(&self.words, raw_sinks)
            .map_err(refusal)?;
        crate::build_state::raw_sinks_warn(self.words.raw_sinks == "warn");
        let flags: Vec<String> = allow.iter().map(|word| word.to_text()).collect();
        self.words.allow = project_settings::project_settings_allowed(&self.words.allow, &flags)
            .map_err(refusal)?;
        Ok(())
    }

    /// **`--cpu=LEVEL`** ([ADR-002](../../docs/specification/adr/adr-002.md)
    /// D6): one of the target's levels, or the build fails naming them. The
    /// baseline is the same build as no level at all.
    pub fn choose_cpu(&mut self, level: Option<&str>) -> Result<()> {
        let Some(level) = level else {
            return Ok(());
        };
        let target = self.build.target;
        let levels = crate::sysroot::cpu_levels(target.triple())?;
        self.words.cpu =
            project_settings::project_settings_chosen_cpu(level.to_text(), &levels, target.name())
                .map_err(refused)?;
        Ok(())
    }

    /// The CPU level as a dimension of the compiled `std` (ADR-002 D6): empty
    /// for the baseline, the level's name, and for `native` the CPU `rustc`
    /// finds on this machine, never the word.
    pub fn cpu_key(&self) -> Result<String> {
        project_settings::project_settings_cpu_key(
            &self.words,
            self.build.target.triple(),
            &SettingsHost,
        )
        .map_err(|e| anyhow!("{e}"))
    }

    /// What Cargo is told for the CPU level (ADR-002 D6, ADR-325).
    pub fn cpu_config(&self) -> Vec<String> {
        project_settings::cpu_config(&self.words, &self.build.target)
    }

    /// **`--cpu` against the user's `RUSTFLAGS`** (#753, ADR-002 D6, Part III
    /// 13.3). Cargo ignores the `rustflags` of `cpu_config` when `RUSTFLAGS` or
    /// `CARGO_ENCODED_RUSTFLAGS` is set, so then the child gets
    /// `CARGO_ENCODED_RUSTFLAGS`: the user's flags, then `-C target-cpu=L` last
    /// (the level wins, the flags still apply). `None` where nothing is needed.
    pub fn cpu_rustflags(&self) -> Result<Option<String>> {
        project_settings::project_settings_cpu_rustflags(
            &self.words,
            self.build.target.triple(),
            &SettingsHost,
        )
        .map_err(|e| anyhow!("{e}"))
    }

    /// **The command line's `--optimization` and `--checks` over the
    /// manifest's** ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md)
    /// D1, D15), each only where it is given.
    pub fn optimize(&mut self, flags: &[String], checks: &[String]) -> Result<()> {
        if !flags.is_empty() {
            let words = String::from(flags.join(","));
            optimizations(&words)?;
            self.build.skip_free_at_exit = skip_free_at_exit(&words);
            self.build.prove_through_loops = prove_through_loops(&words);
            self.words.optimization = words;
        }
        if !checks.is_empty() {
            let words = String::from(checks.join(","));
            (self.build.bounds, self.build.overflow) = proven_checks(&words)?;
            self.words.proven_checks = words;
        }
        Ok(())
    }

    /// The words, for the wrapper. Cargo owns the wrapper's arguments, so the
    /// environment is the only channel the switches can travel down - and they
    /// travel already resolved, because a second resolution is a second chance
    /// to disagree.
    fn as_env(&self) -> Vec<(String, OsString)> {
        project_settings::project_settings_as_env(&self.words)
            .into_iter()
            .map(|(name, word)| (name, OsString::from(word)))
            .collect()
    }

    /// What the driver put in the environment. Absent means the wrapper was run
    /// by hand, and the built-in defaults are the honest answer.
    fn from_env() -> Result<Settings> {
        Settings::of(
            project_settings::project_settings_from_env(
                crate::emit::default_target().name(),
                &SettingsHost,
            )
            .map_err(refusal)?,
        )
    }

    /// The cache's view of this build (ADR-021 D5): the key is
    /// `project_settings::choices_key`'s, and the backend is `"rust"` because it
    /// names **the lowering that produced the artifact**, not the flag the user
    /// typed, and a bare invocation *is* `--backend rust`
    /// ([ADR-004](../../docs/specification/adr/adr-004.md) D1), so the two
    /// spellings share one entry - which is correct, because it is one lowering.
    /// The dimension itself stays in [`orchestrator::cache::Key::build`] (D5, D7)
    /// so that the day a second backend caches, the literal here becomes that
    /// backend's name and the two cannot collide.
    pub fn choices(&self) -> Choices {
        let cpu_key = match self.words.cpu {
            Some(_) => self.cpu_key().unwrap_or_default(),
            None => String::new(),
        };
        let build = &self.build;
        Choices::new(
            project_settings::choices_key(
                &self.words,
                &build.bounds,
                &build.overflow,
                build.skip_free_at_exit,
                build.prove_through_loops,
                &cpu_key,
                build.crate_root,
                build.counts_heap,
                build.every_item_public,
            ),
            "rust",
        )
    }

    /// **The same settings with the package's items below `crate_root`**
    /// (`Build::crate_root`, ADR-rust-boundary-1 D23, #1447). The path is kept once per
    /// distinct text for the life of the process: `Build` is `Copy`, and a
    /// build names one or two roots.
    pub fn rooted_at(&self, crate_root: &str) -> Settings {
        let mut settings = self.clone();
        settings.build.crate_root = kept_root(crate_root);
        settings
    }

    /// What a panic does on this machine (ADR-037 D1), in Cargo's vocabulary.
    fn panic_strategy(&self) -> String {
        project_settings::panic_strategy(&self.build.target)
    }
}

/// Everything one lowering produced.
pub struct Lowered {
    pub rust: String,
    pub ledger: String,
    /// What the ledger was derived from, for `nikaia.derived` beside it
    /// ([ADR-251](../../docs/specification/adr/adr-251.md) D1).
    pub derived: String,
    /// Every `.nika` file that took part, entry first. The wrapper puts these
    /// back into Cargo's dependency info, or a changed module would not
    /// rebuild.
    pub sources: Vec<PathBuf>,
    /// **Every file the program was made from**, absolute: the sources and
    /// what the build read while it ran (`asset`), for a run's record
    /// (#2421).
    pub inputs: Vec<PathBuf>,
    /// Whether the build cache answered instead of the emitter.
    pub reused: bool,
    /// **What the author could promise and has not**
    /// ([ADR-288](../../docs/specification/adr/adr-288.md) D29): the note
    /// [`modules::Program::could_promise`] writes, empty where there is none.
    /// Handed back rather than printed, because the `rustc` wrapper lowers too
    /// and only the command a person ran should say it - once.
    pub notes: String,
    /// **What changed against the committed ledger**
    /// (`ProjectLowerOut::moved`), which a run that denies warnings refuses.
    pub moved: String,
    /// **The prover's answers as this lowering left them**
    /// ([ADR-270](../../docs/specification/adr/adr-270.md) D21, D22), for
    /// [`write_proofs`]: `None` on a cache hit, where nothing was asked, and
    /// outside a project, where there is no file.
    pub proofs: Option<crate::proofs::Book>,
    /// **The cache entry this lowering made, held until [`write_proofs`]
    /// has written the file its key names** (#2446): `None` where the
    /// entry was recorded at once, or the cache answered.
    pub pending: Option<PendingRecord>,
    /// **The lock and the unit it holds an old record of** (#5833), where the
    /// build is `--locked`: the drive refuses it once the ledgers held.
    pub stale_unit: Option<(PathBuf, String)>,
    /// **`<package>.h`**, where this build makes a library and the package
    /// exports entry points (ADR-284 D12).
    pub header: Option<String>,
    /// Its Python binding, which `nikaia bind python` writes (ADR-284 D26).
    pub python: Option<String>,
    /// Its N-API module in C, which `nikaia bind node` writes (ADR-284 D28).
    pub node: Option<String>,
    /// Its Java source, which `nikaia bind java` writes (ADR-284 D34).
    pub java: Option<String>,
    /// **`<package>.js` and `<package>.d.ts`** beside a WebAssembly module
    /// (ADR-284 D22): empty for another target.
    pub js: Option<String>,
    pub dts: Option<String>,
    /// **The run-time checks of raw paths the emitter wrote**
    /// ([ADR-raw-sinks-1](../../docs/specification/adr/adr-raw-sinks-1.md)
    /// D7), by unit, so that [`Project::report`] lowers the program as the
    /// build did and places the backend's messages on the right line.
    pub raw_path_checks: BTreeMap<usize, BTreeMap<i64, i64>>,
    /// **Where each range of the Rust came from** (#3756), for
    /// [`Project::report`]: `None` where neither the emitter nor the cache
    /// gave it, and the report lowers the program again.
    pub map: Option<crate::emit::SourceMap>,
    /// **The warnings the check said** (`ProjectLowerArtifacts::warnings`),
    /// for a batch of test programs, whose wrapper says none of them (#3228).
    pub warnings: String,
}

/// **The packages a project depends on by path**
/// ([ADR-286](../../docs/specification/adr/adr-286.md) D15): the walk is
/// `project_members_packages_of` in `tools/project_members.nika` (P4a); this
/// hands it the manifest and turns a refusal back into its error. `tests`
/// reads its directories called `tests` too (ADR-286 D40).
pub fn packages_of(
    manifest: &Manifest,
    root: &Path,
    announce: bool,
    tests: bool,
) -> Result<Vec<modules::Dependency>> {
    packages_of_view(&manifest_view(manifest, tests), root, announce)
}

/// **The Cargo entry of a package lowered into crate `named`**
/// (ADR-toolchain-package-reach-v1 D1): the nearest `Cargo.toml` at or above
/// the package's directory `at` whose package is that crate.
fn lowered_crate(at: &Path, named: &str) -> Result<toml::value::Table> {
    for dir in at.ancestors() {
        let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let package = text
            .parse::<toml::Table>()
            .ok()
            .and_then(|table| Some(table.get("package")?.get("name")?.as_str()?.to_string()));
        let Some(package) = package.filter(|p| p.replace('-', "_") == named) else {
            continue;
        };
        let mut table = toml::value::Table::new();
        table.insert("package".to_string(), toml::Value::String(package));
        table.insert(
            "path".to_string(),
            toml::Value::String(dir.display().to_string()),
        );
        return Ok(table);
    }
    Err(refused!(
        "the package at {} says `crate = \"{named}\"`, but no Cargo.toml at or above it is the crate `{named}`.\nA package lowered elsewhere is linked as that crate: name the crate its Nikaia is lowered into.",
        at.display()
    ))
}

/// [`packages_of`] for a manifest already read as the walk reads one.
fn packages_of_view(
    view: &ProjectMembersManifest,
    root: &Path,
    announce: bool,
) -> Result<Vec<modules::Dependency>> {
    let host = Manifests::default();
    // Async because it may run `cargo metadata` (ADR-286 D24).
    nikaia_std::rt::exec::block_on(project_members::project_members_packages_of(
        view, root, announce, &host,
    ))
    .map_err(|thrown| host.error(thrown))
}

/// What `tools/project_members.nika` reads of a manifest (P4a): `Manifest`
/// and `toml` stay Rust.
fn manifest_view(manifest: &Manifest, tests: bool) -> ProjectMembersManifest {
    ProjectMembersManifest {
        name: manifest.package_name().map(str::to_text),
        keys: manifest.dependencies().keys().cloned().collect(),
        paths: manifest
            .dependencies()
            .iter()
            .filter_map(|(name, value)| match value {
                Dependency::Path(path) => Some((name.clone(), path.clone())),
                _ => None,
            })
            .collect(),
        versions: manifest
            .file()
            .dependencies
            .iter()
            .filter_map(|(name, declared)| Some((name.clone(), declared.cargo.clone()?)))
            .collect(),
        foreign: manifest.foreign_crates().into_iter().collect(),
        has_build: manifest.has_build_section(),
        uses_in: None,
        within_std: manifest.within_std(),
        described: manifest.described(),
        rust_root: manifest
            .file()
            .rust_library
            .as_ref()
            .and_then(|t| t.root.clone()),
        lowered: manifest
            .file()
            .dependencies
            .iter()
            .filter_map(|(name, declared)| Some((name.clone(), declared.lowered.clone()?)))
            .collect(),
        directories: manifest.file().directories.clone(),
        crate_of: manifest.file().crate_of.clone(),
        tests,
    }
}

/// The manifests the walk read, by the path it read them at, kept for the
/// members it returns; and the error of the one that did not read, which
/// the walk throws as `ProjectMembersRefusal::Manifest`.
#[derive(Default)]
struct Manifests {
    read: std::cell::RefCell<BTreeMap<PathBuf, Manifest>>,
    failed: std::cell::RefCell<Option<anyhow::Error>>,
}

impl ProjectMembersHost for Manifests {
    fn manifest_at(&self, path: &Path) -> Option<ProjectMembersManifest> {
        match Manifest::read(path) {
            Ok(manifest) => {
                let view = manifest_view(&manifest, false);
                self.read.borrow_mut().insert(path.to_path_buf(), manifest);
                Some(view)
            }
            Err(error) => {
                *self.failed.borrow_mut() = Some(error);
                None
            }
        }
    }

    fn shipped(&self) -> PathBuf {
        Sysroot::resolve().packages_dir()
    }

    fn offers_copies(&self, root: &Path) -> bool {
        modules::offers_typed_rules(root)
    }
}

impl Manifests {
    /// A refusal of the walk, as the error it was before the move; a failed
    /// write of its note is the `io::IoError` it threw (ADR-392).
    fn error(
        &self,
        thrown: nikaia_compiler::__NikaiaThrows_ProjectMembersRefusal__io_IoError,
    ) -> anyhow::Error {
        use nikaia_compiler::__NikaiaThrows_ProjectMembersRefusal__io_IoError as Thrown;
        let thrown = match thrown {
            Thrown::ProjectMembersRefusal(thrown) => thrown,
            Thrown::io_IoError(thrown) => return anyhow!("{}", thrown.split().0),
        };
        match thrown.split().0 {
            ProjectMembersRefusal::Manifest => self
                .failed
                .borrow_mut()
                .take()
                .unwrap_or_else(|| anyhow!("a manifest did not read")),
            ProjectMembersRefusal::Refused(why) => refused!("{why}"),
            ProjectMembersRefusal::Unreadable { what, why } => anyhow!(why).context(what),
        }
    }
}

/// One package of a build, and everything needed to generate a crate for it
/// ([ADR-286](../../docs/specification/adr/adr-286.md) D19): the fields of
/// `ProjectMembersMember` (`tools/project_members.nika`, where they are
/// described), and the manifest the generated workspace reads.
#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub root: PathBuf,
    pub manifest: Manifest,
    pub entry: PathBuf,
    pub dependencies: Vec<modules::Dependency>,
    pub fetched: Option<String>,
}

/// Every package of this build, the entry first
/// ([ADR-286](../../docs/specification/adr/adr-286.md) D19): the walk is
/// `project_members_members_of`; each member gets the manifest it read.
pub fn members_of(
    entry_manifest: &Manifest,
    entry_root: &Path,
    tests: bool,
) -> Result<Vec<Member>> {
    let host = Manifests::default();
    let members = nikaia_std::rt::exec::block_on(project_members::project_members_members_of(
        &manifest_view(entry_manifest, tests),
        entry_root,
        &host,
    ))
    .map_err(|thrown| host.error(thrown))?;
    let read = host.read.into_inner();
    members
        .into_iter()
        .enumerate()
        .map(|(at, member)| {
            let path = member.root.join("nikaia.toml");
            let manifest = match (at, read.get(&path)) {
                (0, _) => entry_manifest.clone(),
                (_, Some(manifest)) => manifest.clone(),
                (_, None) => Manifest::read(&path)?,
            };
            Ok(Member {
                name: member.name,
                root: member.root,
                manifest,
                entry: member.entry,
                dependencies: member.dependencies,
                fetched: member.fetched,
            })
        })
        .collect()
}

/// A Rust dependency's table with a relative `path` resolved against the
/// project root ([ADR-286](../../docs/specification/adr/adr-286.md) D17).
///
/// **Absolute, because the file this is written into is not where the author
/// is.** The generated member manifest lives at
/// `target/nikaia/build/<package>/Cargo.toml`
/// ([ADR-286](../../docs/specification/adr/adr-286.md) D19), and a path relative
/// to *that* is a number a person derives from a build layout. The same
/// manifest already writes `nikaia-std` absolute for the same reason.
///
/// A table with no `path` is handed back unchanged, which is every `version`
/// and `git` dependency there is.
pub(crate) fn rooted(value: &toml::Value, root: &Path) -> toml::Value {
    let Some(table) = value.as_table() else {
        return value.clone();
    };
    let Some(declared) = table.get("path").and_then(toml::Value::as_str) else {
        return value.clone();
    };
    let at = Path::new(declared);
    if at.is_absolute() {
        return value.clone();
    }
    let mut table = table.clone();
    table.insert(
        "path".to_string(),
        toml::Value::String(canonical(&root.join(at)).display().to_string()),
    );
    toml::Value::Table(table)
}

pub fn lower(
    input: &Path,
    settings: &Settings,
    no_cache: bool,
    packages: &[modules::Dependency],
) -> Result<Lowered> {
    lower_reading(input, settings, no_cache, packages, None)
}

/// **What a build may read, and where it compiles a parser**
/// ([ADR-310](../../docs/specification/adr/adr-310.md) D4 and D5,
/// [ADR-grammar-build-time-v1](../../../docs/specification/adr/adr-grammar-build-time-v1.md) D3).
///
/// **One function rather than two constructions**, because both of this
/// build's lowerings have to answer the same question. The second one is
/// `Project::report`'s, which rebuilds the source map when the backend had
/// something to say — and when it was handed `Reads::none()` instead, every
/// `comptime` that read a file or ran a grammar evaluated to nothing on that
/// pass, so the emitter refused an item the build had already lowered. What
/// reached the user was this compiler's own internal sentence in place of the
/// backend's message, which is the opposite of what `report` exists for.
///
/// A list that cannot be read fails the build on its own account: a flag that
/// names a file and is quietly treated as *no list* would turn a build that
/// meant to read into one that says a path is not named, which is the wrong
/// sentence about the wrong thing.
fn reads_for(layout: &Layout, allowlist: Option<&Path>) -> Result<assets::Reads> {
    let reads = match allowlist {
        Some(list) => assets::Reads::with(&layout.root, assets::Allowlist::read(list)?),
        None => assets::Reads::at(&layout.root),
    };
    // **Where a grammar's parser is compiled** (issue #178). Beside
    // the cache rather than under the root, which is the rule that file already
    // keeps: a loose `.nika` outside a project has nothing written next to it.
    Ok(reads.building_in(layout.store.with_file_name("build-time")))
}

/// The same, told which allowlist is in effect
/// ([ADR-310](../../docs/specification/adr/adr-310.md) D5).
///
/// `None` is D1, and D1 is what every caller that does not pass the flag gets:
/// a build given no list reads nothing while it builds.
/// **A file and the project it belongs to, read as `nikaia build` reads it**
/// ([ADR-260](../../docs/specification/adr/adr-260.md) D1, D2).
///
/// Inside a project the file is a file of that project: its package is the
/// directory it sits in and its dependencies are the ones the manifest
/// declares, resolved by [`packages_of`] exactly as a build resolves them.
/// Outside one it is standalone and has none but the official packages it
/// takes in (ADR-338 D3) - which is what its `use` lines are then told
/// (`modules::collect_one`).
/// **What a build of one file may read and where it compiles build-time
/// code**: the same [`reads_for`] its lowering uses, for a report that has to
/// answer as the lowering did.
pub fn reads_for_file(input: &Path, allowlist: Option<&Path>) -> Result<assets::Reads> {
    reads_for(&crate::manifest::layout_of(input), allowlist)
}

/// `run` with the project's `nikaia.proofs` open to read
/// ([ADR-270](../../docs/specification/adr/adr-270.md) D4): an explanation
/// infers the ledger and asks the prover as a build does, and answers from
/// the same book; it writes none.
pub fn with_recorded_proofs<R>(input: &Path, run: impl FnOnce() -> R) -> R {
    let layout = crate::manifest::layout_of(input);
    match layout.in_project {
        true => crate::proofs::with_book(crate::proofs::Book::read(&layout.root), run).0,
        false => run(),
    }
}

pub fn read_file(input: &Path) -> Result<(modules::Program, Vec<modules::Dependency>)> {
    let packages = packages_of_file(input, false)?;
    let layout = crate::manifest::layout_of(input);
    match layout.in_project {
        _ if is_program_test(input, &layout) => Ok((
            modules::Program::read_program_test(input, &packages)?,
            packages,
        )),
        false => Ok((
            modules::Program::read_one_open(input, &packages, &modules::Open::new())?,
            packages,
        )),
        true => Ok((modules::Program::read_with(input, &packages)?, packages)),
    }
}

/// [`read_file`]'s dependencies without the program: for a caller that hands
/// them to [`lower_reading`], which reads the program itself, so the files
/// are not parsed and their ledger inferred twice.
pub fn packages_of_file(input: &Path, tests: bool) -> Result<Vec<modules::Dependency>> {
    packages_of_open(input, tests, &modules::Open::new())
}

/// **The official packages a file of no project takes in** (ADR-338 D3): the
/// ones its `use` lines name, in the text `open` holds of it where an editor
/// has it open. A file that cannot be read is refused where it is collected.
fn packages_alone(input: &Path, open: &modules::Open) -> Result<Vec<modules::Dependency>> {
    let text = match open.get(input.display().to_text().as_str()) {
        Some(text) => text.clone(),
        None => std::fs::read_to_string(input).unwrap_or_default().into(),
    };
    let view = project_members::project_members_manifest_of_text(&text, &Manifests::default());
    if view.keys.is_empty() {
        return Ok(Vec::new());
    }
    packages_of_view(&view, input, false)
}

/// [`packages_of_file`], with the files an editor has open.
fn packages_of_open(
    input: &Path,
    tests: bool,
    open: &modules::Open,
) -> Result<Vec<modules::Dependency>> {
    let layout = crate::manifest::layout_of(input);
    if !layout.in_project {
        return packages_alone(input, open);
    }
    let manifest = Manifest::read(&layout.root.join("nikaia.toml"))?;
    // Not announced: `Manifest::find` already read this manifest for the
    // settings, and a note said twice is noise.
    match is_program_test(input, &layout) {
        // **A test program depends on the package** (ADR-testing-v1 D5, #972),
        // under the manifest `nikaia test` builds it with.
        true => packages_of_view(
            &project_tests::project_tests_program_manifest(&layout.root, manifest.file()),
            &layout.root,
            false,
        ),
        false => packages_of(&manifest, &layout.root, false, tests),
    }
}

/// `nikaia check` of a project (#5435), as `project_check_project` asks for
/// it: the settings the command line gives a file, and the reports it asks.
pub struct CheckProject<'a> {
    pub settings: &'a (dyn Fn(&Path) -> Result<Settings> + Sync),
    pub allowlist: Option<&'a Path>,
    pub want: Explain,
}

impl project_check::ProjectCheckProjectHost for CheckProject<'_> {
    /// The settings and the dependencies are the project's, read once for all
    /// of `files`, and a dependency's files are checked once ([`BATCH`]).
    /// Reports print as they are made, so a call that asks one runs in order.
    fn check_programs(&self, files: &[PathBuf]) -> Vec<project_check::ProjectCheckProgramSaid> {
        let Some(first) = files.first() else {
            return Vec::new();
        };
        let refused = |error: &anyhow::Error| project_check::ProjectCheckProgramSaid {
            accepted: false,
            said: diagnostics::error_text(error).into(),
        };
        let shared = (self.settings)(first).and_then(|s| Ok((s, packages_of_file(first, false)?)));
        let (settings, packages) = match shared {
            Ok(shared) => shared,
            Err(error) => return vec![refused(&error)],
        };
        BATCH.store(true, std::sync::atomic::Ordering::Relaxed);
        let order: Vec<usize> = (0..files.len()).collect();
        let threads = self.want.asked().then_some(1);
        crate::sysroot::in_parallel(&order, threads, |k| {
            let (checked, mut said) = said_aside(|| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let (allowed, want) = (self.allowlist, self.want);
                    lower_explaining(&files[k], &settings, true, &packages, allowed, want)
                }))
            });
            // A panic printed what it says itself.
            if let Ok(Err(error)) = &checked {
                said.push_str(&diagnostics::error_text(error));
            }
            project_check::ProjectCheckProgramSaid {
                accepted: matches!(checked, Ok(Ok(_))),
                said: said.into(),
            }
        })
    }

    fn eprint(&self, said: &str) {
        say(said);
    }
}

/// **Whether `input` is a test program** of the project `layout` found,
/// `tests/NAME.nika` (ADR-testing-v1 D5, #972): a program of its own, not a file
/// of a package `tests/` (`project_tests_is_program`).
fn is_program_test(input: &Path, layout: &Layout) -> bool {
    layout.in_project && project_tests::project_tests_is_program(input, &layout.root)
}

/// **The project `nikaia run <file>` builds** ([ADR-260](../../docs/specification/adr/adr-260.md) D4).
///
/// With a `nikaia.toml` above the file it is that project, and the file has to
/// be the binary's entry: a project has one, `src/main.nika`, and running a
/// different file of it would be running something the project does not build.
///
/// With none it is a project kept for the file alone, in the user's cache
/// directory and keyed on the file's path, built through the same Cargo
/// workspace `nikaia build` makes - so a single file behaves as a program and
/// not as a lowering. The interpreter is not used: it handles a part of the
/// language, and a program means one thing (Part I 1.2).
///
/// **The file is checked where it is first.** The kept project holds a copy,
/// and a refusal about the copy would name a path the user never wrote; so the
/// file is lowered under its own name, standalone (D2), and only a file that
/// lowers is copied and built. The copy is rewritten only when its bytes
/// changed, so Cargo's freshness keeps working.
///
/// `command_line` applies the command line's settings (`--refuted-claims`,
/// `--unproved-claims`, `-O`, `--cpu`): to the settings the file is checked
/// with, before that check, and to the project's (#1565).
pub fn project_for_file(
    file: &Path,
    target: Option<&str>,
    no_cache: bool,
    allowlist: Option<&Path>,
    command_line: &dyn Fn(&mut Settings) -> Result<()>,
) -> Result<Project> {
    if !file.is_file() {
        refuse!("{} is not there.", file.display());
    }
    let layout = Layout::resolve(file);
    if layout.in_project {
        let mut project = Project::open(&layout.root, target)?;
        command_line(&mut project.settings)?;
        if canonical(file) != canonical(&project.entry()) {
            refuse!(
                "{}",
                project_drive::project_drive_not_the_entry(file, &project.root, ENTRY)
            );
        }
        return Ok(project);
    }

    let mut settings = Settings::resolve(&Manifest::find(file)?, target)?;
    command_line(&mut settings)?;
    let packages = packages_of_file(file, false)?;
    let lowered = lower_reading(file, &settings, no_cache, &packages, allowlist)?;
    ran_made_from(lowered.pending.is_none().then_some(lowered.inputs));
    let warned = true;

    // The kept project's root, its manifest and the copy of the file:
    // `project_drive_kept_for_file` (`tools/project_drive.nika`).
    let host = KeptHost {
        failed: RefCell::new(None),
    };
    let root = block_on(project_drive::project_drive_kept_for_file(
        file, ENTRY, &host,
    ))
    .map_err(|error| host.failed.take().unwrap_or_else(|| anyhow!("{error}")))?;
    let mut project = Project::open(&root, target)?;
    command_line(&mut project.settings)?;
    project.warned = warned;
    project.written = Some(file.to_path_buf());
    Ok(project)
}

/// **A run of a file outside any project that built its program before**
/// (#2421): what the record of that run (`project_drive_ran`,
/// `tools/project_drive.nika`) holds and what the next one writes, kept
/// while this one builds. `None` where no record is made.
struct Ran {
    record: PathBuf,
    key: std::string::String,
    inputs: Option<Vec<PathBuf>>,
    said: std::string::String,
}

static RAN: std::sync::Mutex<Option<Ran>> = std::sync::Mutex::new(None);

fn ran() -> std::sync::MutexGuard<'static, Option<Ran>> {
    RAN.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// **Says what the build says on stderr**, and keeps it for the run's
/// record (#2421): a run that finds its program built says it again from
/// there, as the build cache replays a warning (`project_lower_reading`).
pub(crate) fn say(text: &str) {
    if SAID_HERE
        .with(|here| here.borrow_mut().as_mut().map(|kept| kept.push_str(text)))
        .is_some()
    {
        return;
    }
    eprint!("{text}");
    if let Some(ran) = ran().as_mut() {
        ran.said.push_str(text);
    }
}

thread_local! {
    /// Set while a worker checks a unit beside others (#1949): what [`say`]
    /// says is kept here, and said in the units' order after.
    static SAID_HERE: std::cell::RefCell<Option<std::string::String>> =
        const { std::cell::RefCell::new(None) };
}

/// `run`, with what it would [`say`] kept and handed back instead.
fn said_aside<R>(run: impl FnOnce() -> R) -> (R, std::string::String) {
    let outer = SAID_HERE.with(|here| here.replace(Some(std::string::String::new())));
    let out = run();
    let said = SAID_HERE
        .with(|here| here.replace(outer))
        .unwrap_or_default();
    (out, said)
}

/// The files the program of this run was made from; `None` makes no record.
fn ran_made_from(inputs: Option<Vec<PathBuf>>) {
    if let Some(ran) = ran().as_mut() {
        ran.inputs = inputs;
    }
}

/// **What a run's program was built under besides its files** (#2421): this
/// compiler, the toolchain, `std`'s bundle, the settings after the command
/// line, the allowlist and the variables a build reads. `None` where the
/// program would not be built by `rustc` alone (`run_fast`).
fn ran_key(settings: &Settings, allowlist: Option<&Path>) -> Option<std::string::String> {
    let triple = crate::emit::host_target()?;
    if crate::run_fast::cargo_sets_linker_or_flags(triple.triple()) {
        return None;
    }
    // The plain bundle's stamp: most programs link that one, and both are
    // built from the same `std` (ADR-327 D9 as amended).
    let bundle = crate::comptime_run::run_bundle(false).ok()?;
    let mut key = std::format!(
        "{}\n{}\n{}\n{settings:?}\n{allowlist:?}\n",
        crate::compiler_identity(),
        crate::comptime_run::rustc_version(),
        bundle.stamp,
    );
    let mut vars: Vec<(std::ffi::OsString, std::ffi::OsString)> = std::env::vars_os()
        .filter(|(name, _)| project_drive::project_drive_ran_var(&name.to_string_lossy()))
        .collect();
    vars.sort();
    for (name, value) in vars {
        key.push_str(&std::format!("{name:?}={value:?}\n"));
    }
    Some(key)
}

/// **`nikaia run` of a file outside any project, run again unchanged**
/// (#2421): its program runs at once, with what its build said said again,
/// and nothing is read, checked or lowered. Otherwise this run's record is
/// made ready, for [`DriveHost`] to write before it starts the program, and
/// the caller builds. Nothing where the cache is off or `file` is a
/// project's.
pub fn run_again(
    file: &Path,
    target: Option<&str>,
    no_cache: bool,
    allowlist: Option<&Path>,
    command_line: &dyn Fn(&mut Settings) -> Result<()>,
    program_args: &[String],
) -> Option<i32> {
    if no_cache || !file.is_file() || Layout::resolve(file).in_project {
        return None;
    }
    let mut settings = Settings::resolve(&Manifest::find(file).ok()?, target).ok()?;
    command_line(&mut settings).ok()?;
    let key = ran_key(&settings, allowlist)?;
    let (root, _) = project_drive::project_drive_kept_root(file, &Layout::user_cache_dir());
    let record = project_drive::project_drive_ran_record(&root, &file.display().to_text());
    if let Some((binary, said)) = block_on(project_drive::project_drive_ran(&record, &key)) {
        eprint!("{said}");
        // Used now, for the pruning of the slots and of the user cache.
        if let Some(slot) = binary.parent() {
            let _ = std::fs::File::options()
                .append(true)
                .open(slot.join("key"))
                .and_then(|held| held.set_modified(std::time::SystemTime::now()));
        }
        orchestrator::cache::use_entry(&root);
        let code = run_directly(&binary, program_args, &launch_vars(Some(file)));
        return Some(code.unwrap_or_else(|error| {
            eprintln!("Error: {error:#}");
            1
        }));
    }
    *ran() = Some(Ran {
        record,
        key,
        inputs: None,
        said: std::string::String::new(),
    });
    None
}

/// What `project_drive_kept_for_file` asks of the compiler: the user's cache
/// and [`write_if_changed`]; a refusal of the write is kept in `failed`.
struct KeptHost {
    failed: RefCell<Option<anyhow::Error>>,
}

impl project_drive::ProjectDriveKeptHost for KeptHost {
    fn user_cache_dir(&self) -> PathBuf {
        Layout::user_cache_dir()
    }

    fn use_entry(&self, entry: &Path) {
        orchestrator::cache::use_entry(entry);
    }

    fn write_if_changed(&self, path: &Path, text: &str) -> HostResult<()> {
        write_if_changed(path, text).map(|_| ()).map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }
}

pub fn lower_reading(
    input: &Path,
    settings: &Settings,
    no_cache: bool,
    packages: &[modules::Dependency],
    allowlist: Option<&Path>,
) -> Result<Lowered> {
    lower_explaining(
        input,
        settings,
        no_cache,
        packages,
        allowlist,
        Explain::default(),
    )
}

/// [`lower_reading`], answering the explanations `want` asks for over the
/// program it reads (#727): one read, one inference and one proof for both.
pub fn lower_explaining(
    input: &Path,
    settings: &Settings,
    no_cache: bool,
    packages: &[modules::Dependency],
    allowlist: Option<&Path>,
    want: Explain,
) -> Result<Lowered> {
    let open = modules::Open::new();
    let (out, proofs, exported, pending, stale_unit, inputs, raw_path_checks, map) =
        with_lower_host(
            input,
            settings,
            no_cache,
            packages,
            allowlist,
            &open,
            false,
            want,
            |host, in_project| match crate::proofs::with_walks(want.walk_folder(), || {
                block_on(project_lower::project_lower_reading(host, in_project))
            })? {
                Ok(out) => {
                    host.bound(&out.rust)?;
                    Ok((
                        out,
                        host.proofs.take(),
                        host.exported.take(),
                        host.pending.take(),
                        host.stale_unit(),
                        host.inputs(),
                        host.raw_path_checks.take(),
                        host.map.take(),
                    ))
                }
                Err(error) => Err(host.failed.take().unwrap_or_else(|| anyhow!("{error}"))),
            },
        )??;
    let (rust, ledger) = (out.rust, out.ledger);

    // **A library's entry points get their wrappers and their header**
    // (ADR-284 D4, D7, D12), whether the cache answered or not; the header
    // carries the digest of the ledger this lowering wrote.
    let digest = crate::assets::digest(ledger.as_bytes());
    let (rust, header, python, node, java, js, dts) = match exported {
        Some(exported) => (
            rust + &exported.rust,
            Some(
                exported
                    .header
                    .replace(crate::cexport::LEDGER_DIGEST, &digest)
                    .into(),
            ),
            Some(
                exported
                    .python
                    .replace(crate::cexport::LEDGER_DIGEST, &digest)
                    .into(),
            ),
            Some(
                exported
                    .node
                    .replace(crate::cexport::LEDGER_DIGEST, &digest)
                    .into(),
            ),
            Some(
                exported
                    .java
                    .replace(crate::cexport::LEDGER_DIGEST, &digest)
                    .into(),
            ),
            Some(
                exported
                    .js
                    .replace(crate::cexport::LEDGER_DIGEST, &digest)
                    .into(),
            ),
            Some(
                exported
                    .dts
                    .replace(crate::cexport::LEDGER_DIGEST, &digest)
                    .into(),
            ),
        ),
        None => (rust, None, None, None, None, None, None),
    };

    Ok(Lowered {
        rust,
        ledger,
        derived: out.derived,
        sources: out.sources,
        inputs,
        reused: out.reused,
        notes: out.notes,
        moved: out.moved,
        proofs,
        pending,
        stale_unit,
        header,
        python,
        node,
        java,
        js,
        dts,
        raw_path_checks,
        map,
        warnings: out.warnings,
    })
}

/// **What `nikaia lsp` shows of the file `input`** (#1347): its program read
/// as `nikaia check` reads it, the files in `open` as the editor holds them,
/// and checked; then it stops - no emitter, no cache, no ledger written. Each
/// finding comes back as data beside the file it is about, warnings too; a
/// refusal that has no finding of its own (a manifest, a file that cannot be
/// read) is one on `input`, with no code, at its first byte. `alone` reads
/// `input` as a file of no project, whatever directory it names: an editor's
/// document with no `file://` path (#1365). `tests` reads the program as
/// `nikaia test` builds it, so its `test` blocks are checked too (ADR-testing-v1 D1;
/// `nikaia fix`, #1974). `units` names the files of the program that was
/// checked, none where it could not be read (#6413).
pub fn diagnose(
    input: &Path,
    open: &modules::Open,
    alone: bool,
    tests: bool,
) -> nikaia_compiler::lsp::LspChecked {
    let mut units = Vec::new();
    let (checked, mut found) = diagnostics::collecting(|| -> Result<()> {
        let (manifest, packages) = match alone {
            true => (Manifest::default(), packages_alone(input, open)?),
            false => (
                Manifest::find(input)?,
                packages_of_open(input, tests, open)?,
            ),
        };
        let mut settings = Settings::resolve(&manifest, None)?;
        settings.words.tests = tests;
        with_lower_host(
            input,
            &settings,
            true,
            &packages,
            None,
            open,
            alone,
            Explain::default(),
            |host, _| {
                use project_lower::ProjectLowerHost;
                let checked = host
                    .read_program()
                    .and_then(|()| host.infer_program())
                    .and_then(|()| block_on(project_lower::project_lower_check(host)).map(|_| ()))
                    .map_err(|error| host.failed.take().unwrap_or_else(|| anyhow!("{error}")));
                units = host
                    .program
                    .borrow()
                    .as_ref()
                    .map_or_else(Vec::new, check_units);
                checked
            },
        )?
    });
    if let Err(error) = checked
        && !found.iter().any(|(_, shown)| !shown.warning)
    {
        found.push((
            input.display().to_text(),
            diagnostics::refusal_shown(&format!("{error:#}"), 0),
        ));
    }
    nikaia_compiler::lsp::LspChecked { found, units }
}

/// **Where the name at byte `offset` of `input` is declared** (#1396): its
/// program read and checked as [`diagnose`] does, then the use there looked up
/// in what the check of `input` resolved (`tools/check_declared.nika`). The
/// file's path, the declaration's span and the name it declares; nothing where
/// the place names nothing resolved or `input` was not checked (it does not
/// parse).
pub fn definition(
    input: &Path,
    open: &modules::Open,
    alone: bool,
    offset: i64,
) -> Option<(String, crate::ast::Span, String)> {
    checked_unit(input, open, alone, |program, at, facts| {
        let views: Vec<_> = program
            .units
            .iter()
            .map(|unit| unit.parsed.view())
            .collect();
        let (file, span, name) =
            nikaia_compiler::check_declared::declared_site(&views, at as i64, facts, offset)?;
        Some((
            program.units[file as usize].path.display().to_text(),
            span,
            name,
        ))
    })
}

/// **What the check of `input` narrated** (ADR-text-representation-v2 D35, #2514): each
/// give and each reuse, by the first byte of its site, for the language
/// server's inlay hints; read and checked as [`definition`] does.
pub fn narrated(input: &Path, open: &modules::Open, alone: bool) -> BTreeSet<(i64, String)> {
    checked_unit(input, open, alone, |_, _, facts| {
        Some(facts.narrated.clone())
    })
    .unwrap_or_default()
}

/// `input`'s program read and checked as [`diagnose`] does, and `ask` handed
/// it with `input`'s unit and the facts its check left; nothing where `input`
/// was not checked (it does not parse).
fn checked_unit<R>(
    input: &Path,
    open: &modules::Open,
    alone: bool,
    ask: impl FnOnce(&modules::Program, usize, &nikaia_compiler::check_facts::CheckFacts) -> Option<R>,
) -> Option<R> {
    let (found, _) = diagnostics::collecting(|| -> Result<Option<R>> {
        let (manifest, packages) = match alone {
            true => (Manifest::default(), packages_alone(input, open)?),
            false => (
                Manifest::find(input)?,
                packages_of_open(input, false, open)?,
            ),
        };
        let settings = Settings::resolve(&manifest, None)?;
        with_lower_host(
            input,
            &settings,
            true,
            &packages,
            None,
            open,
            alone,
            Explain::default(),
            |host, _| {
                use project_lower::ProjectLowerHost;
                host.read_program().ok()?;
                host.infer_program().ok()?;
                // A refusal still leaves the facts of what was checked.
                let _ = block_on(project_lower::project_lower_check(host));
                let program = host.program.borrow();
                let program = program.as_ref()?;
                let at = program.units.iter().position(|unit| unit.path == input)?;
                let facts = host.unit_facts.borrow();
                ask(program, at, facts.get(&at)?)
            },
        )
    });
    found.ok().flatten()
}

/// The files of `program` as the check is handed them (`check_open`).
fn check_units(program: &modules::Program) -> Vec<project_lower::CheckUnit> {
    program
        .units
        .iter()
        .map(|unit| project_lower::CheckUnit {
            path: unit.path.display().to_text(),
            dependency: unit.foreign(),
        })
        .collect()
}

/// What `nikaia lsp` asks of the compiler (`tools/lsp.nika`, #1347):
/// [`diagnose`], [`definition`] and [`narrated`].
pub struct Lsp;

impl nikaia_compiler::lsp::LspHost for Lsp {
    fn diagnose(
        &self,
        entry: &str,
        open: &BTreeMap<String, String>,
        alone: bool,
        tests: bool,
    ) -> nikaia_compiler::lsp::LspChecked {
        diagnose(Path::new(entry), open, alone, tests)
    }

    fn definition(
        &self,
        entry: &str,
        open: &BTreeMap<String, String>,
        alone: bool,
        offset: i64,
    ) -> Option<(String, crate::ast::Span, String)> {
        definition(Path::new(entry), open, alone, offset)
    }

    fn narrated(
        &self,
        entry: &str,
        open: &BTreeMap<String, String>,
        alone: bool,
    ) -> BTreeSet<(i64, String)> {
        narrated(Path::new(entry), open, alone)
    }
}

/// The [`LowerHost`] of a build of `input`, handed to `run` with whether the
/// input is in a project: what [`lower_reading`] and [`diagnose`] share.
/// `alone` reads the input as a file of no project ([`diagnose`]).
#[allow(clippy::too_many_arguments)]
fn with_lower_host<R>(
    input: &Path,
    settings: &Settings,
    no_cache: bool,
    packages: &[modules::Dependency],
    allowlist: Option<&Path>,
    open: &modules::Open,
    alone: bool,
    want: Explain,
    run: impl FnOnce(&LowerHost<'_>, bool) -> R,
) -> Result<R> {
    let entry = project_members::project_members_program_of(input, &mut |root: &Path| {
        crate::manifest::directories_of(root)
    });
    let input = entry.as_path();
    // `Layout` decides where the lock and the store go, and guarantees that
    // outside a `nikaia.toml` project nothing is written into the source tree.
    // It also names the unit relative to its root: an absolute path is D7's
    // first failure direction, a key that moves with the checkout.
    let layout = crate::manifest::layout_of(input);
    // **A test program is read as `nikaia test` builds it** (ADR-testing-v1 D5,
    // #972): alone, with the package as its dependency, in no project.
    let program_test = !alone && is_program_test(input, &layout);
    let layout = match program_test || alone {
        true => Layout::alone(input),
        false => layout,
    };
    let unit = String::from(layout.unit_name(input));
    // **What this build may read, resolved before anything is read**
    // ([ADR-310](../../docs/specification/adr/adr-310.md) D4, D5).
    let reads = reads_for(&layout, allowlist)?;
    // **The level `target::has` answers for in a `comptime`** (ADR-371 D6).
    crate::comptime_run::build_for_cpu(
        settings.cpu_key().unwrap_or_default(),
        settings.build.target.triple(),
    );
    let choices = match reads.list_digest() {
        Some(digest) => settings.choices().reading(digest),
        None => settings.choices(),
    };
    // **And what this build's boundaries say**
    // ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D5). A description is
    // a file a person edits, so an edit has to reach the next build - which it
    // did not, and failed open while it did not.
    // A package's own are read where its files are checked, so those of
    // `packages` are in it, and those of the project a `crate` directory is in.
    let described: Vec<PathBuf> = std::iter::once(layout.root.clone())
        .chain(crate::manifest::crate_of(&layout.root).map(|(_, project)| project))
        .chain(packages.iter().map(|package| package.root.clone()))
        .collect();
    let choices = choices.describing(crate::describe::descriptions_beside(&described));
    // **The committed proofs are an input** (#448): a recorded answer is what
    // the lowering uses, so the file belongs in the key once it exists.
    let choices = match layout.in_project {
        true => choices.proving(block_on(project_members::project_members_proofs_digest(
            &layout.root,
            &ForeignHost,
        ))),
        false => choices,
    };

    // A cache that cannot be opened is a slower build, never a failed one
    // (D12). The steps from here on are Nikaia (`project_lower_reading`,
    // ADR-294, #125, P5b); the program, the cache, the check and the emitter
    // stay Rust behind [`LowerHost`].
    let host = LowerHost {
        input,
        settings,
        no_cache,
        packages,
        unit,
        layout: &layout,
        program_test,
        open,
        reads: &reads,
        want,
        choices: RefCell::new(Some(choices)),
        gathered: RefCell::new(None),
        trees: RefCell::default(),
        program: RefCell::new(None),
        key_source: RefCell::new(String::new()),
        cache: RefCell::new(None),
        exported: RefCell::new(None),
        foreign: RefCell::new(None),
        book: RefCell::new(None),
        checking: RefCell::new(None),
        checked_facts: RefCell::new(BTreeMap::new()),
        par_sites: RefCell::new(Vec::new()),
        pieces_lost: RefCell::new(Vec::new()),
        raw_path_checks: RefCell::new(BTreeMap::new()),
        map: RefCell::new(None),
        unit_facts: RefCell::new(BTreeMap::new()),
        ahead: RefCell::new(BTreeMap::new()),
        ahead_own: RefCell::new(BTreeMap::new()),
        explained: RefCell::new(BTreeMap::new()),
        published: RefCell::new(BTreeMap::new()),
        warned: RefCell::new(String::new()),
        proofs: RefCell::new(None),
        pending: RefCell::new(None),
        failed: RefCell::new(None),
    };
    Ok(run(&host, layout.in_project))
}

/// What `project_lower_reading` asks of the compiler (`tools/project_lower.nika`,
/// P5b): the program, the cache and the build's choices it holds, the check
/// and the emitter over them, and what they leave for [`Lowered`]. A refusal
/// of a `throws` method is kept in `failed` and handed back unchanged.
struct LowerHost<'a> {
    input: &'a Path,
    settings: &'a Settings,
    no_cache: bool,
    packages: &'a [modules::Dependency],
    unit: String,
    layout: &'a Layout,
    /// Whether the input is a test program (ADR-testing-v1 D5, #972).
    program_test: bool,
    /// The files an editor has open, read as it holds them (#1347): empty
    /// for every build but `nikaia lsp`'s.
    open: &'a modules::Open,
    reads: &'a assets::Reads,
    /// The explanations asked for, answered over this lowering's program.
    want: Explain,
    /// The key's choices; named with the program's paths once it is read.
    choices: RefCell<Option<Choices>>,
    /// The program's files as read, until its ledger is inferred (#2395).
    gathered: RefCell<Option<modules::Gathered>>,
    /// Its files' syntax trees, where `check --tree` asked for them.
    trees: RefCell<Vec<modules::Tree>>,
    program: RefCell<Option<modules::Program>>,
    key_source: RefCell<String>,
    cache: RefCell<Option<Cache>>,
    exported: RefCell<Option<crate::cexport::Exported>>,
    /// The boundary the check read, for the emitter.
    foreign: RefCell<Option<Foreign>>,
    /// The prover's book between the check and the emitter.
    book: RefCell<Option<crate::proofs::Book>>,
    /// What the check of the units reads once for all of them, while it runs.
    checking: RefCell<Option<Checking>>,
    checked_facts: RefCell<BTreeMap<usize, nikaia_compiler::check_facts::CheckFacts>>,
    /// Every `par_iter` call of the program's own units and the execution
    /// their check chose, and the `NK2119` each would say (ADR-async-v7 D32).
    par_sites: RefCell<Vec<nikaia_compiler::order::ParSite>>,
    pieces_lost: RefCell<Vec<nikaia_compiler::modules::SyncLost>>,
    /// The calls of each unit whose path from outside is checked where they
    /// run (ADR-raw-sinks-1 D7), for the emitter.
    raw_path_checks: RefCell<BTreeMap<usize, BTreeMap<i64, i64>>>,
    /// **Where each range of the lowered Rust came from**, emitted or taken
    /// from the cache (`MAP`), for [`Project::report`] (#3756).
    map: RefCell<Option<crate::emit::SourceMap>>,
    /// Each unit's facts, by its place in the program, for `nikaia lsp`'s
    /// [`definition`] (#1396): empty for every other build.
    unit_facts: RefCell<BTreeMap<usize, nikaia_compiler::check_facts::CheckFacts>>,
    /// The dependencies' units `check_ahead` checked on every core (#1949),
    /// by their place: what each check gave and said, until `check_unit`
    /// says it in the program's order.
    ahead: RefCell<BTreeMap<usize, (Result<String>, std::string::String)>>,
    /// The package's own units `check_ahead` checked on every core (#3112):
    /// what each check gave, said and found, until `check_unit` says it and
    /// keeps its facts in the program's order.
    ahead_own: RefCell<OwnAhead>,
    /// What `--bounds` checked of each own unit (#727), by its place: the
    /// unit's check where it asked what the build asks.
    explained: RefCell<BTreeMap<usize, check::Checked>>,
    published: RefCell<BTreeMap<String, crate::prove::Published>>,
    /// What the lowering warned of, until the Nikaia side says it.
    warned: RefCell<String>,
    /// The book as the lowering left it, in a project.
    proofs: RefCell<Option<crate::proofs::Book>>,
    /// The entry `record_once_proofs_written` holds (#2446).
    pending: RefCell<Option<PendingRecord>>,
    failed: RefCell<Option<anyhow::Error>>,
}

/// **Set for the `rustc` wrapper of a `--locked` build**
/// (`project_drive_cargo_env`): it lowers the program again, and leaves
/// `nikaia.lock` alone as its drive does (#5833).
const LOCKED_VAR: &str = "NIKAIA_LOCKED";

/// The lock written after a lowering of `unit`, without the units whose files
/// are gone (#6241); a `--locked` build never writes it (#5833).
fn save_lock(cache: &mut Cache, layout: &Layout, unit: &str) -> Result<()> {
    if crate::proofs::locked() || std::env::var_os(LOCKED_VAR).is_some() {
        return Ok(());
    }
    cache.forget(&crate::manifest::units_gone(layout, cache, unit));
    cache.save()
}

impl LowerHost<'_> {
    /// The lock's line of this unit renewed after a hit (#5833).
    fn renew_lock(&self) {
        let mut cache = self.cache.borrow_mut();
        let Some(cache) = cache.as_mut() else {
            return;
        };
        let changed = cache.refresh(&self.unit, &self.key_source.borrow(), &self.layout.root)
            || !crate::manifest::units_gone(self.layout, cache, &self.unit).is_empty();
        if changed && let Err(error) = save_lock(cache, self.layout, &self.unit) {
            eprintln!("warning: the build cache could not be updated: {error:#}");
        }
    }

    /// This unit and its lock (a `crate` directory's is its project's, #6241)
    /// where the build is `--locked` and the committed lock holds
    /// an old record of it (#5833), or else a unit it names whose file is
    /// gone (#6241). Read from the file, not from the cache at
    /// hand: a miss has recorded this build there, and `--no-cache` has none.
    fn stale_unit(&self) -> Option<(PathBuf, String)> {
        if !crate::proofs::locked() || !self.layout.in_project {
            return None;
        }
        let cache = Cache::open(
            &self.layout.lock,
            &self.layout.store,
            env!("NIKAIA_RUSTC_VERSION"),
            crate::compiler_identity(),
        )
        .ok()?;
        if cache.stale(&self.unit, &self.key_source.borrow(), &self.layout.root) {
            return Some((self.layout.lock.clone(), self.unit.clone()));
        }
        crate::manifest::units_gone(self.layout, &cache, &self.unit)
            .into_iter()
            .next()
            .map(|unit| (self.layout.lock.clone(), unit))
    }
}

/// An own unit checked ahead, by its place: what its check gave, what it
/// said, and its facts (#3112).
type OwnAhead = BTreeMap<
    usize,
    (
        Result<String>,
        std::string::String,
        Option<nikaia_compiler::check_facts::CheckFacts>,
    ),
>;

/// **A cache entry held until the `nikaia.proofs` its key names is
/// written** (ADR-270 D4, D22, #2446). The committed proofs are in the key,
/// so a lowering that leaves the file to be written cannot be recorded under
/// the key it was looked up with: the next lookup, the build's own `rustc`
/// wrapper's, reads the file as written. Recorded after [`write_proofs`],
/// under that file's digest, and only where the file then holds exactly what
/// the lowering asked.
pub struct PendingRecord {
    layout: Layout,
    unit: String,
    source: String,
    reads: BTreeMap<std::string::String, std::string::String>,
    choices: Choices,
    artifacts: Artifacts,
    /// Whether the warnings stored narrate a change to the committed
    /// `nikaia.contracts` (`NK2402`, `NK2403`), and the file they were said
    /// against: such a warning is not repeated once the build has written
    /// it (ADR-297 D12), so an entry holding one is not recorded when the
    /// file changed. Any other warning is replayed by a cache hit as said,
    /// so it keeps the entry (#1949: a dependency's `NK1261` kept the
    /// binary's lowering out of the cache, and the build's `rustc` wrapper
    /// inferred its ledger a second time).
    warned: bool,
    committed: Option<std::string::String>,
}

impl PendingRecord {
    /// Records the entry against the `nikaia.proofs` `book` was written to
    /// (`project_write_settled`: a dependency's file need only cover it);
    /// a failure is a warning, as [`project_lower::ProjectLowerHost::record`]'s.
    fn record(self, book: &crate::proofs::Book, dependency: bool) {
        if !block_on(project_write::project_write_settled(
            book,
            &self.layout.root,
            dependency,
        )) {
            return;
        }
        let now = std::fs::read_to_string(self.layout.root.join("nikaia.contracts")).ok();
        if self.warned && now != self.committed {
            return;
        }
        let choices =
            self.choices
                .proving(block_on(project_members::project_members_proofs_digest(
                    &self.layout.root,
                    &ForeignHost,
                )));
        let stored = Cache::open(
            &self.layout.lock,
            &self.layout.store,
            env!("NIKAIA_RUSTC_VERSION"),
            crate::compiler_identity(),
        )
        .and_then(|mut cache| {
            cache.record(
                &self.unit,
                &self.source,
                self.reads,
                &choices,
                &self.artifacts,
            )?;
            save_lock(&mut cache, &self.layout, &self.unit)
        });
        if let Err(error) = stored {
            eprintln!("warning: the build cache could not be updated: {error:#}");
        }
    }
}

/// **What the check of a program's units reads once** (`check_open`), for
/// each unit's check after: the package names, the contracts that moved, the
/// dependencies' promises and whether the facts are the emitter's.
struct Checking {
    modules: BTreeSet<String>,
    /// The packages whose own `tests/` the input is a program of (ADR-testing-v1
    /// D14): their non-`pub` names are reachable from it.
    tested: BTreeSet<String>,
    newly: check::Newly,
    promised: Ledger,
    facts_reusable: bool,
    /// **What a copied file of the program is checked against, where it
    /// reads packages its manifest does not name** (#5085): every package's
    /// name, and what each promised. `modules` and `promised` are then without
    /// those, which no file the program wrote may name.
    copied: Option<(BTreeSet<String>, Ledger)>,
    /// What the bounds walks of the program's own units read alike, built
    /// once for the check by the first of them (#5048); `None` where the
    /// library could not be read, which each unit's check then says.
    alike: std::sync::OnceLock<Option<crate::BoundsAlike>>,
}

type HostResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// **One unit of `program` checked** (ADR-286), its questions placed in its
/// file, a dependency's asked from its own package's `nikaia.proofs`
/// (`proofs::for_unit`): what it warned, or its refusal.
/// **The calls of a checked unit whose path from outside is checked where
/// they run** ([ADR-raw-sinks-1](../../docs/specification/adr/adr-raw-sinks-1.md)
/// D7): what `raw-sinks = "warn"` lets through, for the emitter.
fn raw_path_checks_of(
    facts: &nikaia_compiler::check_facts::CheckFacts,
    unit: &modules::Unit,
    settings: &Settings,
) -> BTreeMap<i64, i64> {
    project_check::project_check_raw_path_checks(
        &facts.raw_paths,
        &settings.words.raw_sinks,
        &settings.words.allow,
        said_of(unit),
    )
}

/// The package a finding in `unit` is said of, as `allow` names one: the
/// program's own `""`, for a directory of the project too (ADR-286 D37).
fn said_of(unit: &modules::Unit) -> &str {
    match unit.inside {
        true => "",
        false => unit.package.as_deref().unwrap_or(""),
    }
}

fn check_unit_of(
    unit: &modules::Unit,
    program: &modules::Program,
    checking: &Checking,
    around: Around<'_>,
    settings: &Settings,
    facts: Option<&mut Option<nikaia_compiler::check_facts::CheckFacts>>,
    before: Option<check::Checked>,
) -> Result<String> {
    // A dependency's file and a copy of one name packages the program's own
    // files do not (#5085).
    let taken = unit.package.is_some() || unit.parsed.copied_from.is_some();
    let (modules, promised, around) = match &checking.copied {
        Some((modules, promised)) if taken => (
            modules,
            promised,
            Around {
                package: None,
                ..around
            },
        ),
        _ => (&checking.modules, &checking.promised, around),
    };
    // A unit `taken` is checked against a ledger of its own.
    let around = Around {
        package: around.package.filter(|_| !unit.inside),
        alike: match taken || around.beside.len() < 2 {
            true => None,
            false => checking
                .alike
                .get_or_init(|| {
                    let library = foreign_library(around.foreign).ok()?;
                    Some(crate::bounds_alike(
                        &unit.parsed,
                        promised,
                        &library,
                        around.beside,
                    ))
                })
                .as_ref(),
        },
        ..around
    };
    // Which ledger (issue #159) is Nikaia's (`project_check.nika`).
    let contracts = nikaia_compiler::project_check::project_check_contracts_of(
        unit.package.as_deref(),
        &program.as_its_own,
        &program.contracts,
        promised,
    );
    let today = unit
        .parsed
        .copied_from
        .is_some()
        .then(|| nikaia_compiler::modules::contracts_of_today(contracts));
    let contracts = today.as_ref().unwrap_or(contracts);
    crate::proofs::for_unit(&unit.path, &unit.source, unit.foreign(), || {
        check(
            &unit.parsed,
            contracts,
            modules,
            around,
            &unit.path,
            &unit.source,
            &settings.words.refuted_claims,
            &settings.words.unproved_claims,
            // A dependency's `allow` (ADR-prover-refusals-v1 D5) is decided
            // in `project_check_check`.
            &settings.words.unproved_checks,
            &settings.words.raw_sinks,
            &settings.words.allow,
            said_of(unit),
            settings.library(),
            &unit.paths,
            settings.memory_only(),
            facts,
            before,
        )
    })
    // What a library's copied file warns of (#5012), the library's own check
    // says already, under the names it writes.
    .map(|warned| match unit.parsed.copied_from {
        Some(_) => String::new(),
        None => warned,
    })
}

impl LowerHost<'_> {
    /// **The check `--bounds` ran of own unit `at`, where it is this one**
    /// (#727): it asked what the build asks where the facts are reusable (no
    /// module, no contract that moved, the promises the contracts) and the
    /// library `std`'s.
    fn before_of(&self, at: usize, keep: bool, foreign: &Foreign) -> Option<check::Checked> {
        match keep
            && foreign.descriptions.functions.is_empty()
            && foreign.descriptions.types.is_empty()
        {
            true => self.explained.borrow_mut().remove(&at),
            false => None,
        }
    }

    /// The artifacts `made` is stored as in the cache.
    fn artifacts_of(&self, made: &project_lower::ProjectLowerArtifacts) -> Artifacts {
        let lost: Vec<&str> = made
            .lost
            .iter()
            .flat_map(|lost| [lost.key.as_str(), lost.said.as_str()])
            .collect();
        let theirs: Vec<&str> = made.theirs.iter().map(String::as_str).collect();
        // An empty map is correct and usual: with no list in effect nothing
        // can be read at all.
        let mut artifacts = Artifacts::new()
            .with(RUST, &made.rust)
            .with(CONTRACTS, &made.ledger)
            .with(DERIVED, &made.derived)
            .with(WARNINGS, &made.warnings)
            .with(PROMISE, &made.promise)
            .with(LOST, entry_text(&lost))
            .with(KEEPERS, keepers_entry(&made.keepers))
            .with(THEIRS, entry_text(&theirs));
        if let Some(map) = self.map.borrow().as_ref() {
            artifacts = artifacts.with(MAP, map.to_text());
        }
        if self.settings.library() {
            let said = self.export_said();
            let exported = self.exported.borrow();
            let fields: Vec<&str> = match exported.as_ref() {
                None => vec![&said],
                Some(e) => vec![
                    &said, &e.rust, &e.header, &e.python, &e.node, &e.java, &e.js, &e.dts,
                ],
            };
            artifacts = artifacts.with(EXPORTED, entry_text(&fields));
        }
        artifacts
    }

    /// **Every file the program was made from** (#2421): its sources, and
    /// what it read while it was built, this time or, where the cache
    /// answered, when its entry was made.
    fn inputs(&self) -> Vec<PathBuf> {
        let mut read: std::collections::BTreeSet<std::string::String> =
            self.reads_taken().into_keys().collect();
        if let Some(cache) = self.cache.borrow().as_ref() {
            read.extend(cache.assets_of(&self.unit));
        }
        let read = read.into_iter().map(|path| self.layout.root.join(path));
        project_lower::ProjectLowerHost::source_paths(self)
            .into_iter()
            .chain(read)
            .map(|path| std::path::absolute(&path).unwrap_or(path))
            .collect()
    }

    /// What the build read, as the cache records it.
    fn reads_taken(&self) -> BTreeMap<std::string::String, std::string::String> {
        self.reads
            .taken()
            .into_iter()
            .map(|(read, digest)| (read.into(), digest.into()))
            .collect()
    }

    /// **The binding of `nikaia bind` narrowed to its features** (ADR-393
    /// D5): with `[features]`, the bindings are written again over the entry
    /// points the core and the chosen features reach in the lowered `rust`
    /// (`features_kept`); the library and its header stay whole.
    fn bound(&self, rust: &str) -> Result<()> {
        let settings = self.settings;
        if !settings.library() || settings.words.bind.is_none() {
            return Ok(());
        }
        let Ok(manifest) = Manifest::read(&self.layout.root.join("nikaia.toml")) else {
            return Ok(());
        };
        let features = &manifest.file().features;
        if features.is_empty() || self.exported.borrow().is_none() {
            return Ok(());
        }
        // A cache hit read no program (#2395): narrowing reads it.
        if self.program.borrow().is_none() {
            self.inferred()?;
        }
        let package = manifest
            .package_name()
            .map(str::to_text)
            .unwrap_or_else(|| settings.words.symbol_prefix.clone());
        let kept = nikaia_compiler::project_features::features_kept(
            rust,
            features,
            &package,
            settings.words.bind_features.as_deref(),
        )
        .map_err(|refusal| anyhow!("{refusal}"))?;
        let narrowed = crate::cexport::export(
            &self.program(),
            &settings.words.symbol_prefix,
            &package,
            settings.build.target.has_threads(),
            &settings.words.target,
            Some(&kept),
        )?;
        if let Some(exported) = self.exported.borrow_mut().as_mut() {
            let (python, node, java) = match narrowed {
                Some(narrowed) => (narrowed.python, narrowed.node, narrowed.java),
                None => (String::new(), String::new(), String::new()),
            };
            exported.python = python;
            exported.node = node;
            exported.java = java;
        }
        Ok(())
    }

    /// What a unit's check said, for the Nikaia side: its warnings, or the
    /// refusal it tallied; any other failure kept to be handed back.
    fn unit_said(&self, checked: Result<String>) -> HostResult<project_lower::UnitSaid> {
        match checked {
            Ok(said) => Ok(project_lower::UnitSaid::Warned(said)),
            Err(e) => match e.downcast_ref::<diagnostics::Refused>() {
                Some(tally) if tally.at.is_none() && tally.finding.is_none() => {
                    Ok(project_lower::UnitSaid::Refused(tally.message.clone()))
                }
                _ => self.held(Err(e)),
            },
        }
    }

    /// `result` for the Nikaia side, its error kept to be handed back.
    fn held<T>(&self, result: Result<T>) -> HostResult<T> {
        result.map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }

    /// **The program's ledger inferred** over the files `read_program` read
    /// (#2395), once: with an option's computed default compiled where this
    /// build compiles its `comptime`s (ADR-321 D1, ADR-option-default-v1 D1), since the
    /// ledger records the value, and with the prover's recorded answers open
    /// ([ADR-270](../../docs/specification/adr/adr-270.md) D4): the
    /// inference asks the prover too, and those questions are the build's as
    /// much as the check's. Outside a project there is no file.
    fn inferred(&self) -> Result<()> {
        if self.program.borrow().is_some() {
            return Ok(());
        }
        let gathered = self
            .gathered
            .borrow_mut()
            .take()
            .expect("the program is read first");
        let book = match (self.layout.in_project, AS_DEPENDENCY.with(|d| d.get())) {
            (true, false) => crate::proofs::Book::read(&self.layout.root),
            (true, true) => crate::proofs::Book::read_held(&self.layout.root),
            (false, _) => crate::proofs::Book::default(),
        };
        // **The bundle a `comptime` links against, started now** (#4407):
        // it builds while the ledger is inferred, not alone in the check.
        if self.reads.build_time_dir().somewhere() {
            crate::comptime_run::bundle_ahead_for(gathered.parsed());
        }
        let (program, book) = crate::proofs::with_book(book, || {
            crate::comptime_run::defaults_compiled_in(self.reads.build_time_dir().place(), || {
                gathered.infer(self.packages)
            })
        });
        *self.book.borrow_mut() = Some(book);
        let mut program = program?;
        program.entry_shown_as = shown_as();
        // **Said in the build's trace** (`NIKAIA_WRAPPER_TRACE`): which
        // lowering inferred a ledger, and so which one a cache hit spared.
        block_on(project_settings::project_settings_trace(
            TRACE_VAR,
            Some(&self.package_exported()),
            false,
            "ledger inferred",
            &SettingsHost,
        ));
        *self.program.borrow_mut() = Some(program);
        Ok(())
    }

    /// The package name a library's entry points are read under.
    fn package_exported(&self) -> String {
        Manifest::read(&self.layout.root.join("nikaia.toml"))
            .ok()
            .and_then(|m| m.package_name().map(str::to_text))
            .unwrap_or_else(|| self.settings.words.symbol_prefix.clone())
    }

    /// What a library's entry points are read under, stored with them in
    /// the cache (#2395): a hit under other words is a miss.
    fn export_said(&self) -> String {
        let words = &self.settings.words;
        format!(
            "{}\n{}\n{}",
            words.symbol_prefix,
            self.package_exported(),
            words.target
        )
    }

    fn program(&self) -> std::cell::Ref<'_, modules::Program> {
        std::cell::Ref::map(self.program.borrow(), |program| {
            program.as_ref().expect("the program is read first")
        })
    }

    fn choices(&self) -> std::cell::Ref<'_, Choices> {
        std::cell::Ref::map(self.choices.borrow(), |choices| {
            choices.as_ref().expect("the choices are set")
        })
    }
}

impl project_lower::ProjectLowerHost for LowerHost<'_> {
    fn read_program(&self) -> HostResult<()> {
        // Part I 9.1: a package is a directory, so a build is every `.nika`
        // beside the entry - and the cache cannot be asked about a program
        // until the program is known.
        //
        // **Outside a project it is the one file.** A package is a directory *of a
        // project*, which is what a `nikaia.toml` declares; a directory of loose
        // examples is a directory of programs, and compiling one of them must not
        // pull in the other ten (ADR-286 D1, `modules::collect_one`). It takes in
        // the official packages it names (ADR-338 D3).
        //
        // **Only the files** (#2395): they are all the key is made of, and a
        // hit needs no more; `infer_program` infers the ledger on a miss.
        let (input, packages) = (self.input, self.packages);
        let read = || match (self.settings.words.tests, self.layout.in_project) {
            _ if self.program_test => {
                modules::Gathered::program_test_open(input, packages, self.open)
            }
            (true, in_project) => {
                modules::Gathered::for_tests_open(input, packages, in_project, self.open)
            }
            (false, true) => modules::Gathered::with_open(input, packages, self.open),
            (false, false) => modules::Gathered::one_open(input, packages, self.open),
        };
        let (gathered, trees) = modules::with_trees(self.want.tree, read);
        *self.trees.borrow_mut() = trees;
        let gathered = self.held(gathered)?;
        // **The files only `nikaia test` reads are no part of it** (ADR-286
        // D40): the source is the lockfile's, one for every build; they are a
        // choice of this one.
        let (every, for_tests) = {
            let (every, for_tests) = gathered.sources_by_tests(packages);
            let between = "\n// --- unit ---\n";
            (every.join(between), for_tests.join(between))
        };
        *self.key_source.borrow_mut() = String::from(every);
        // **What the output names is part of the key** (0.0.239): the abort table
        // names each file as it was handed to the compiler (ADR-300 D9), so a
        // lowering cached for `/abs/one.nika` and reused for `one.nika` named the
        // first path in the second program's aborts. A choice, and not part of
        // the source, because the source's hash is the lockfile's.
        let shown_as = shown_as();
        let choices = self
            .choices
            .borrow_mut()
            .take()
            .expect("the choices are set");
        // **And what each file was read as** (ADR-source-place-v1): the
        // package's name and version stand in its manifest, not in a source.
        // **And what its packages' ledgers say** (#6240): they are written
        // before this one is lowered, and move with packages beneath them.
        *self.choices.borrow_mut() = Some(choices.naming(format!(
            "{}\n{}{for_tests}{}{}",
            gathered.shown_paths(shown_as.as_deref()).join("\n"),
            gathered.packages_read(),
            project_members::project_members_directories_key(packages),
            crate::contracts::shipped_key(packages),
        )));
        *self.gathered.borrow_mut() = Some(gathered);
        Ok(())
    }

    fn infer_program(&self) -> HostResult<()> {
        let (inferred, trees) = modules::with_trees(self.want.tree, || self.inferred());
        // The files were read again with their spreads written out.
        if !trees.is_empty() {
            *self.trees.borrow_mut() = trees;
        }
        self.held(inferred)
    }

    fn explain_asked(&self) -> bool {
        self.want.asked()
    }

    fn explain(&self) -> HostResult<()> {
        // The book the check reads, open while the report asks the prover:
        // its answers are the ones the lowering then takes.
        let book = self.book.borrow_mut().take().unwrap_or_default();
        // Its walks are the report's own, not the check's (ADR-check-walk-v1 D2).
        let (said, book) = crate::proofs::without_walks(|| {
            crate::proofs::with_book(book, || {
                explain_keeping(&self.program(), self.settings, self.want, self.reads)
            })
        });
        *self.book.borrow_mut() = Some(book);
        *self.explained.borrow_mut() = self.held(said)?;
        Ok(())
    }

    fn open_cache(&self) {
        if self.no_cache {
            return;
        }
        match Cache::open(
            &self.layout.lock,
            &self.layout.store,
            env!("NIKAIA_RUSTC_VERSION"),
            crate::compiler_identity(),
        ) {
            Ok(cache) => *self.cache.borrow_mut() = Some(cache),
            Err(error) => eprintln!("warning: the build cache is unavailable: {error:#}"),
        }
    }

    fn source_paths(&self) -> Vec<PathBuf> {
        match self.program.borrow().as_ref() {
            Some(program) => program.units.iter().map(|unit| unit.path.clone()).collect(),
            None => self
                .gathered
                .borrow()
                .as_ref()
                .expect("the program is read first")
                .paths(),
        }
    }

    fn could_promise(&self) -> String {
        self.program().could_promise()
    }

    fn committed_ledger(&self) -> Option<Ledger> {
        std::fs::read_to_string(self.layout.root.join("nikaia.contracts"))
            .ok()
            .and_then(|text| nikaia_compiler::ledger::read(&text).ok())
    }

    fn sync_lost(&self) -> Vec<nikaia_compiler::modules::SyncLost> {
        self.program().lost_sync_all()
    }

    fn par_sites(&self) -> Vec<nikaia_compiler::order::ParSite> {
        self.par_sites.borrow().clone()
    }

    fn pieces_lost(&self) -> Vec<nikaia_compiler::modules::SyncLost> {
        self.pieces_lost.borrow().clone()
    }

    fn keepers(&self) -> BTreeMap<String, BTreeMap<String, Vec<String>>> {
        self.program().keepers.clone()
    }

    fn theirs(&self) -> Vec<String> {
        let program = self.program();
        program
            .as_its_own
            .keys()
            .filter(|name| !program.lowered.contains_key(*name))
            .cloned()
            .collect()
    }

    fn export(&self) -> HostResult<()> {
        let settings = self.settings;
        if !settings.library() {
            return Ok(());
        }
        let exported = crate::cexport::export(
            &self.program(),
            &settings.words.symbol_prefix,
            &self.package_exported(),
            settings.build.target.has_threads(),
            &settings.words.target,
            None,
        );
        *self.exported.borrow_mut() = self.held(exported)?;
        Ok(())
    }

    fn cached(&self) -> Option<project_lower::ProjectLowerArtifacts> {
        let cache = self.cache.borrow();
        let artifacts = cache
            .as_ref()?
            .lookup(
                &self.unit,
                &self.key_source.borrow(),
                &self.choices(),
                &self.layout.root,
            )
            .filter(|artifacts| {
                artifacts.has_all(&[
                    RUST, CONTRACTS, DERIVED, WARNINGS, PROMISE, LOST, KEEPERS, THEIRS,
                ])
            })?;
        let get = |name| artifacts.get(name).expect("checked above");
        // An entry from before the map was kept has none: the report then
        // lowers the program again.
        *self.map.borrow_mut() = artifacts
            .get(MAP)
            .and_then(crate::emit::SourceMap::from_text);
        // **A library's entry points come from the entry too** (#2395),
        // stored with what they were read under: another package name is a
        // miss.
        if self.settings.library() {
            let exported = entry_list(artifacts.get(EXPORTED)?)?;
            let (said, fields) = exported.split_first()?;
            if *said != self.export_said() {
                return None;
            }
            *self.exported.borrow_mut() = match fields {
                [] => None,
                [rust, header, python, node, java, js, dts] => Some(crate::cexport::Exported {
                    rust: rust.to_text(),
                    header: header.to_text(),
                    python: python.to_text(),
                    node: node.to_text(),
                    java: java.to_text(),
                    js: js.to_text(),
                    dts: dts.to_text(),
                }),
                _ => return None,
            };
        }
        let lost = entry_list(get(LOST))?;
        let lost = lost
            .chunks(2)
            .map(|pair| match pair {
                [key, said] => Some(nikaia_compiler::modules::SyncLost {
                    key: key.to_text(),
                    said: said.to_text(),
                }),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let made = project_lower::ProjectLowerArtifacts {
            rust: get(RUST).to_text(),
            ledger: get(CONTRACTS).to_text(),
            derived: get(DERIVED).to_text(),
            warnings: get(WARNINGS).to_text(),
            promise: get(PROMISE).to_text(),
            lost,
            keepers: keepers_of_entry(get(KEEPERS))?,
            theirs: entry_list(get(THEIRS))?
                .into_iter()
                .map(str::to_text)
                .collect(),
        };
        drop(cache);
        self.renew_lock();
        Some(made)
    }

    fn record(&self, made: &project_lower::ProjectLowerArtifacts) {
        let artifacts = self.artifacts_of(made);
        let mut cache = self.cache.borrow_mut();
        let Some(cache) = cache.as_mut() else {
            return;
        };
        let stored = cache
            .record(
                &self.unit,
                &self.key_source.borrow(),
                self.reads_taken(),
                &self.choices(),
                &artifacts,
            )
            .and_then(|()| save_lock(cache, self.layout, &self.unit));
        if let Err(error) = stored {
            // The outputs are in hand; only the next build is slower.
            eprintln!("warning: the build cache could not be updated: {error:#}");
        }
    }

    fn record_once_proofs_written(&self, made: &project_lower::ProjectLowerArtifacts) {
        // Without a cache there is nothing to record, now or later.
        if self.cache.borrow().is_none() {
            return;
        }
        *self.pending.borrow_mut() = Some(PendingRecord {
            layout: self.layout.clone(),
            unit: self.unit.clone(),
            source: self.key_source.borrow().clone(),
            reads: self.reads_taken(),
            choices: self.choices().clone(),
            artifacts: self.artifacts_of(made),
            warned: made.warnings.contains("[NK2402]") || made.warnings.contains("[NK2403]"),
            committed: std::fs::read_to_string(self.layout.root.join("nikaia.contracts")).ok(),
        });
    }

    fn proofs_settled(&self) -> bool {
        !PROOFS_WRITTEN.with(|written| written.get())
            || self
                .proofs
                .borrow()
                .as_ref()
                .is_none_or(|book| book.searched == 0 && book.as_recorded(&self.layout.root))
    }

    fn in_the_wrapper(&self) -> bool {
        std::env::var_os(WRAPPER_MARKER).is_some() || WARNED.with(|warned| warned.get())
    }

    fn eprint(&self, text: &str) {
        // `nikaia lsp` keeps the findings as data instead (#1347).
        if !diagnostics::is_collecting() {
            say(text);
        }
    }

    fn check_open(&self) -> Vec<project_lower::CheckUnit> {
        let layout = self.layout;
        let program = self.program();
        // Every unit is checked against the *program's* contracts, not its
        // own: `utils::double` is a name `main.nika` may write, and the
        // type checker resolves it in the one place any name is resolved.
        let modules = program.package_names();
        // **Read once per lowering and not per unit** (ADR-rust-boundary-1 D1): the
        // boundary is the build's, and every unit of it stands at the same
        // one. `layout.root` is the project this input belongs to, and
        // outside a project there is no manifest and therefore nothing
        // declared.
        let foreign = match layout.in_project {
            true => foreign_of(&layout.root),
            false => project_members::project_members_no_foreign(),
        };
        // **The committed ledger against the one this build inferred**
        // ([ADR-308](../../docs/specification/adr/adr-308.md) D11), read
        // once for the package rather than once per unit: the question is
        // whether a *contract* moved, and a contract belongs to the
        // package.
        let mut newly = newly(&layout.root, &program.contracts);
        newly.keepers = program.keepers.clone();
        // **And the program's own files against what each dependency
        // promised** (ADR-288 D28), not what its body happens to be: an
        // `"inferred"` `sync` reads as *may pause* across the boundary.
        let promised = program.contracts_as_promised();
        // **Nor against a package their manifest does not name** (#5085).
        let (modules, promised, copied) = match program.beneath.is_empty() {
            true => (modules, promised, None),
            false => (
                modules.difference(&program.beneath).cloned().collect(),
                nikaia_compiler::modules::contracts_without(&promised, &program.beneath),
                Some((modules, promised)),
            ),
        };
        // **The check's facts are the emitter's** where the check asked
        // exactly what `check::propagation_against` asks: the unit's own
        // ledger the emitter's, no module and no contract that moved
        // (#727).
        let facts_reusable = foreign.packages(&modules).is_empty()
            && foreign.over_std.functions.is_empty()
            && foreign.over_std.types.is_empty()
            && newly.thrown.is_empty()
            && newly.keeps.is_empty()
            && promised == *program.contracts;
        let units = check_units(&program);
        let tested = self
            .packages
            .iter()
            .filter(|dependency| {
                project_tests::project_tests_tests_of(&dependency.root, self.input)
            })
            .map(|dependency| dependency.name.clone())
            .collect();
        *self.checking.borrow_mut() = Some(Checking {
            modules,
            tested,
            newly,
            promised,
            facts_reusable,
            copied,
            alike: std::sync::OnceLock::new(),
        });
        *self.checked_facts.borrow_mut() = BTreeMap::new();
        *self.par_sites.borrow_mut() = Vec::new();
        *self.pieces_lost.borrow_mut() = Vec::new();
        *self.raw_path_checks.borrow_mut() = BTreeMap::new();
        *self.foreign.borrow_mut() = Some(foreign);
        units
    }

    fn unit_source(&self, at: i64) -> String {
        self.program().units[at as usize].source.clone()
    }

    fn check_unit(&self, at: i64) -> HostResult<project_lower::UnitSaid> {
        // **Checked ahead** (#1949): said now, in the program's order.
        if let Some((checked, said)) = self.ahead.borrow_mut().remove(&(at as usize)) {
            say(&said);
            return self.unit_said(checked);
        }
        let settings = self.settings;
        let program = self.program();
        let at = at as usize;
        let unit = &program.units[at];
        let checking = self.checking.borrow();
        let checking = checking.as_ref().expect("the check is open");
        let foreign = self.foreign.borrow();
        let foreign = foreign.as_ref().expect("the check is open");
        // Collected for every unit, because every unit is checked against
        // the same program (`ADR-286`) and a `comptime` in any of them may
        // call into any other.
        let beside: Vec<&crate::parser::Parsed> =
            program.units.iter().map(|unit| &unit.parsed).collect();
        let around = Around {
            foreign,
            newly: &checking.newly,
            beside: &beside,
            reads: self.reads,
            tested: &checking.tested,
            package: None,
            alike: None,
        };
        let lsp = diagnostics::is_collecting();
        let keep = checking.facts_reusable && unit.package.is_none();
        // **Checked ahead** (#3112): said now, in the program's order; its
        // facts kept below as a unit checked here keeps them.
        let ahead = self.ahead_own.borrow_mut().remove(&at);
        let (checked, facts) = match ahead {
            Some((checked, said, facts)) => {
                say(&said);
                (checked, facts)
            }
            None => {
                let mut facts = None;
                let before = self.before_of(at, keep, foreign);
                // **The prover's recorded answers** ([ADR-270](../../docs/specification/adr/adr-270.md)
                // D4, D21, #448): open since the program was read, while it is
                // checked and lowered, and written back beside `nikaia.contracts`
                // after.
                let book = self
                    .book
                    .borrow_mut()
                    .take()
                    .expect("the program is read first");
                // **`nikaia lsp` asks where a name is declared** (#1396): every
                // unit's facts, a refused unit's too, kept apart from the emitter's.
                let (checked, book) = crate::proofs::with_book(book, || {
                    check_unit_of(
                        unit,
                        &program,
                        checking,
                        around,
                        settings,
                        // Asked of every unit: the calls `raw-sinks = "warn"`
                        // checks where they run are read off them (ADR-raw-sinks-1 D7).
                        Some(&mut facts),
                        before,
                    )
                });
                *self.book.borrow_mut() = Some(book);
                (checked, facts)
            }
        };
        if lsp && let Some(facts) = &facts {
            self.unit_facts.borrow_mut().insert(at, facts.clone());
        }
        if let Ok(_) = &checked
            && let Some(facts) = &facts
        {
            let checks = raw_path_checks_of(facts, unit, settings);
            if !checks.is_empty() {
                self.raw_path_checks.borrow_mut().insert(at, checks);
            }
        }
        // **How each `par_iter` call runs** (ADR-async-v7 D32), in Nikaia.
        if let Ok(_) = &checked
            && unit.package.is_none()
            && let Some(facts) = &facts
        {
            let sites = nikaia_compiler::order::par_sites_checked(
                &unit.parsed.program.items,
                &unit.parsed.interner,
                &unit.parsed.aliases,
                facts,
                &program.contracts,
                crate::emit::std_ledger(),
            );
            let lost = nikaia_compiler::modules::lost_pieces_all(
                &sites,
                &program.pauses,
                &mut |finding: &nikaia_compiler::check_state::CheckFinding| {
                    crate::diagnostics::render_finding(
                        finding,
                        &unit.path.display().to_text(),
                        &unit.source,
                    )
                },
            );
            self.par_sites.borrow_mut().extend(sites);
            self.pieces_lost.borrow_mut().extend(lost);
        }
        if let Ok(_) = &checked
            && keep
            && let Some(facts) = facts
        {
            self.checked_facts.borrow_mut().insert(at, facts);
        }
        self.unit_said(checked)
    }

    fn check_ahead(&self, ats: &[i64]) {
        // **`nikaia lsp` keeps every unit's facts** and says nothing: each
        // unit is checked in its turn, as `check_unit` checks it.
        if diagnostics::is_collecting() {
            return;
        }
        let settings = self.settings;
        let program = self.program();
        let checking = self.checking.borrow();
        let checking = checking.as_ref().expect("the check is open");
        let foreign = self.foreign.borrow();
        let foreign = foreign.as_ref().expect("the check is open");
        let beside: Vec<&crate::parser::Parsed> =
            program.units.iter().map(|unit| &unit.parsed).collect();
        let around = Around {
            foreign,
            newly: &checking.newly,
            beside: &beside,
            reads: self.reads,
            tested: &checking.tested,
            package: None,
            alike: None,
        };
        let program = &*program;
        // **The package's own units**, on every core with the build's book
        // open on each worker (#3112): what a worker found is added to the
        // book after, in the units' order, and each unit's facts wait for
        // `check_unit`.
        let own: Vec<usize> = ats
            .iter()
            .map(|at| *at as usize)
            .filter(|at| program.units.get(*at).is_some_and(|unit| !unit.foreign()))
            .collect();
        if !own.is_empty() {
            // **What the units read, made once for all of them** (#2685,
            // #3110), against the ledgers `check` checks an own unit with:
            // without it each unit's walk reads every file of the program.
            let library = foreign_library(foreign).ok();
            let facts = library
                .as_deref()
                .and_then(|library| check::PackageFacts::of(&beside, &checking.promised, library));
            let around = Around {
                package: facts.as_ref(),
                ..around
            };
            let befores: Vec<std::sync::Mutex<Option<check::Checked>>> = own
                .iter()
                .map(|at| {
                    let keep = checking.facts_reusable && program.units[*at].package.is_none();
                    std::sync::Mutex::new(self.before_of(*at, keep, foreign))
                })
                .collect();
            let mut order: Vec<i64> = (0..own.len() as i64).collect();
            order.sort_by_key(|k| {
                std::cmp::Reverse(program.units[own[*k as usize]].parsed.program.items.len())
            });
            let book = self
                .book
                .borrow_mut()
                .take()
                .expect("the program is read first");
            let (done, book) = crate::proofs::with_book(book, || {
                crate::proofs::in_parallel(&order, |k| {
                    let k = k as usize;
                    let unit = &program.units[own[k]];
                    let before = befores[k]
                        .lock()
                        .map(|mut held| held.take())
                        .unwrap_or(None);
                    let mut facts = None;
                    let (checked, said) = said_aside(|| {
                        check_unit_of(
                            unit,
                            program,
                            checking,
                            around,
                            settings,
                            Some(&mut facts),
                            before,
                        )
                    });
                    (checked, said, facts)
                })
            });
            *self.book.borrow_mut() = Some(book);
            self.ahead_own
                .borrow_mut()
                .extend(own.into_iter().zip(done));
        }
        // A dependency's unit: its own package's book answers it
        // (ADR-270 D23, `proofs::for_unit`), so the workers need none of the
        // build's, and it keeps no facts.
        let ats: Vec<usize> = ats
            .iter()
            .map(|at| *at as usize)
            .filter(|at| program.units.get(*at).is_some_and(|unit| unit.foreign()))
            .collect();
        // The largest first, so no core is left with a long file at the end.
        let mut order: Vec<i64> = (0..ats.len() as i64).collect();
        order.sort_by_key(|k| {
            std::cmp::Reverse(program.units[ats[*k as usize]].parsed.program.items.len())
        });
        let done = crate::proofs::in_parallel(&order, |k| {
            let unit = &program.units[ats[k as usize]];
            // Its facts only for the calls `raw-sinks = "warn"` checks
            // where they run (ADR-raw-sinks-1 D7).
            let mut facts = None;
            let (checked, said) = said_aside(|| {
                check_unit_of(
                    unit,
                    program,
                    checking,
                    around,
                    settings,
                    Some(&mut facts),
                    None,
                )
            });
            let checks = match (&checked, &facts) {
                (Ok(_), Some(facts)) => raw_path_checks_of(facts, unit, settings),
                _ => BTreeMap::new(),
            };
            ((checked, said), checks)
        });
        let mut ahead = self.ahead.borrow_mut();
        let mut raw = self.raw_path_checks.borrow_mut();
        for (at, (checked, checks)) in ats.into_iter().zip(done) {
            if !checks.is_empty() {
                raw.insert(at, checks);
            }
            ahead.insert(at, checked);
        }
    }

    fn check_package(&self) -> Option<project_lower::UnitSaid> {
        let foreign = self.foreign.borrow();
        let found = nikaia_compiler::foreign::foreign_own_published(&foreign.as_ref()?.own);
        if found.is_empty() {
            return None;
        }
        // Named as the files of the program are: from where the build runs.
        let path = self.layout.root.join(CONTRACTS).join("crate.contracts");
        let here = std::env::current_dir().unwrap_or_default();
        let shown = path
            .strip_prefix(&here)
            .unwrap_or(&path)
            .display()
            .to_text();
        let text = &foreign.as_ref()?.own.entries;
        let lines: Vec<&str> = text.split('\n').collect();
        for finding in &found {
            let rendered = diagnostics::render_finding_in(finding, &shown, &lines);
            if !diagnostics::is_collecting() {
                say(&format!("{rendered}"));
            }
        }
        Some(project_lower::UnitSaid::Refused(
            project_check::project_check_summary(&found, 0),
        ))
    }

    fn walk_asked(&self) -> bool {
        self.want.walk
    }

    fn walks(&self) -> nikaia_compiler::check_steps::CheckWalks {
        crate::proofs::walks_taken()
    }

    fn unit_number(&self, at: i64) -> i64 {
        crate::proofs::walk_unit(&self.program().units[at as usize].parsed)
    }

    fn unit_functions(&self, at: i64) -> nikaia_compiler::check_tree::CheckTreeFunctions {
        // The file as written, its `test` blocks not made functions.
        let unit = &self.program().units[at as usize];
        let parsed = unit.proved.as_ref().unwrap_or(&unit.parsed);
        nikaia_compiler::check_tree::check_tree_functions(&parsed.program, &parsed.interner)
    }

    fn tree_asked(&self) -> bool {
        self.want.tree
    }

    fn trees(&self) -> Vec<modules::Tree> {
        self.trees.borrow_mut().split_off(0)
    }

    // ADR-platform-layer-v1: the folder made and handed through.
    fn tree_folder(&self) -> HostResult<nikaia_std::fs::Root> {
        let folder = TREE_FOLDER.get().map_or("", |folder| folder.as_str());
        self.held(crate::proofs::folder_made(folder, "the syntax tree"))
    }

    fn check_close(&self, refused: &[String]) -> HostResult<()> {
        *self.checking.borrow_mut() = None;
        if !refused.is_empty() {
            let mut said = refused.join(", ");
            // **A `--locked` build's missing entries, beside the errors**
            // (ADR-270 D19 as amended on #2977, D22): it searched nothing,
            // so what the file lacks is not proved.
            if let Some(book) = self.book.borrow().as_ref()
                && let Some(missing) =
                    project_write::project_write_locked_missing(&self.layout.root, book)
            {
                said.push('\n');
                said.push_str(missing.as_str());
            }
            return self.held(Err(diagnostics::refuse(said)));
        }
        Ok(())
    }

    fn in_a_batch(&self) -> bool {
        in_a_batch()
    }

    fn digest(&self, text: &str) -> String {
        assets::digest(text.as_bytes())
    }

    fn batch_said(&self, key: &str) -> Option<project_lower::UnitSaid> {
        BATCH_CHECKED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(key)
            .cloned()
    }

    fn batch_remember(&self, key: &str, said: &project_lower::UnitSaid) {
        BATCH_CHECKED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(key.to_text(), said.clone());
    }

    fn emit(&self) -> HostResult<String> {
        let mut program = self
            .program
            .borrow_mut()
            .take()
            .expect("the program is read first");
        // **The described crates' boundary reaches the emitter**
        // (ADR-rust-boundary-1 D20), which the checker above already read it for.
        program.described = std::sync::Arc::new(
            self.foreign
                .borrow()
                .as_ref()
                .expect("the program is checked first")
                .descriptions
                .clone(),
        );
        program.checked_facts = std::mem::take(&mut *self.checked_facts.borrow_mut());
        // **Kept, not taken**: [`Lowered`] hands them to `report`.
        program.raw_path_checks = self.raw_path_checks.borrow().clone();
        let book = self
            .book
            .borrow_mut()
            .take()
            .expect("the program is checked first");
        let (lowered, book) = crate::proofs::with_book(book, || {
            program.emit_reading(self.settings.build, self.reads)
        });
        *self.program.borrow_mut() = Some(program);
        let lowered = self.held(lowered)?;
        if self.layout.in_project {
            *self.proofs.borrow_mut() = Some(book);
        }
        *self.published.borrow_mut() = lowered.published;
        *self.warned.borrow_mut() = lowered.warnings;
        *self.map.borrow_mut() = Some(lowered.map);
        Ok(lowered.rust)
    }

    fn contracts(&self) -> Ledger {
        Ledger::clone(&self.program().contracts)
    }

    fn emit_warned(&self) -> String {
        std::mem::take(&mut *self.warned.borrow_mut())
    }

    fn published(&self) -> BTreeMap<String, crate::prove::Published> {
        std::mem::take(&mut *self.published.borrow_mut())
    }

    fn render(&self, ledger: &Ledger) -> (String, String) {
        (
            nikaia_compiler::ledger_text::ledger_text(&ledger),
            nikaia_compiler::ledger_text::derived_text(&ledger),
        )
    }

    fn unused_reads(&self) -> Vec<String> {
        self.reads.unused()
    }

    fn changed_contracts(
        &self,
        now: &Ledger,
        committed: &Ledger,
        keepers: &BTreeMap<String, BTreeMap<String, Vec<String>>>,
        theirs: &[String],
    ) -> String {
        // The packages this program depends on: their entries in the ledger are
        // theirs, and a contract they changed is said in their own build.
        crate::prove::changed_contracts(now, committed, keepers, |key| {
            !key.split_once("::")
                .is_some_and(|(package, _)| theirs.iter().any(|their| their == package))
        })
    }

    fn parse_ledger(&self, text: &str) -> Option<Ledger> {
        nikaia_compiler::ledger::read(text).ok()
    }
}

/// The names a lowering stores its outputs under.
pub const RUST: &str = "rust";
pub const CONTRACTS: &str = "contracts";
/// What the contract was derived from, `nikaia.derived`
/// ([ADR-251](../../docs/specification/adr/adr-251.md) D1).
pub const DERIVED: &str = "derived";
/// The warnings the check said while it made the lowering, said again when it
/// is reused.
pub const WARNINGS: &str = "warnings";
/// **What a hit says its notes with** (#2395), stored so a hit infers no
/// ledger: the note on what the program could promise (ADR-288 D29), each
/// `pub` function's warning that it can pause now (D32), the impls that keep
/// each trait method's parameters (ADR-277 D17), the packages the program
/// depends on, and a library's entry points (ADR-284 D4).
const PROMISE: &str = "promise";
/// **Where each range of the lowered Rust came from** (`SourceMap::to_text`,
/// #3756): a hit places the backend's messages without lowering again.
const MAP: &str = "map";
const LOST: &str = "lost-sync";
const KEEPERS: &str = "keepers";
const THEIRS: &str = "theirs";
const EXPORTED: &str = "exported";

/// Texts as one artifact: each as its length in bytes, `:`, and itself.
fn entry_text(items: &[&str]) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(&item.len().to_string());
        out.push(':');
        out.push_str(item);
    }
    out
}

/// [`entry_text`] read back; `None` where it is not one.
fn entry_list(mut text: &str) -> Option<Vec<&str>> {
    let mut out = Vec::new();
    while !text.is_empty() {
        let (len, rest) = text.split_once(':')?;
        let len: usize = len.parse().ok()?;
        out.push(rest.get(..len)?);
        text = rest.get(len..)?;
    }
    Some(out)
}

/// The keepers as one artifact: each method, the number of its parameters,
/// and each parameter, the number of its impls and each impl.
fn keepers_entry(keepers: &BTreeMap<String, BTreeMap<String, Vec<String>>>) -> String {
    let counts: Vec<String> = keepers
        .values()
        .flat_map(|by| {
            std::iter::once(format!("{}", by.len()))
                .chain(by.values().map(|i| format!("{}", i.len())))
        })
        .collect();
    let mut counted = counts.iter();
    let mut items: Vec<&str> = Vec::new();
    for (method, by_parameter) in keepers {
        items.push(method);
        items.push(counted.next().expect("one count each"));
        for (parameter, impls) in by_parameter {
            items.push(parameter);
            items.push(counted.next().expect("one count each"));
            items.extend(impls.iter().map(String::as_str));
        }
    }
    entry_text(&items)
}

/// [`keepers_entry`] read back.
fn keepers_of_entry(text: &str) -> Option<BTreeMap<String, BTreeMap<String, Vec<String>>>> {
    let mut items = entry_list(text)?.into_iter();
    let mut out = BTreeMap::new();
    while let Some(method) = items.next() {
        let parameters: usize = items.next()?.parse().ok()?;
        let mut by_parameter = BTreeMap::new();
        for _ in 0..parameters {
            let parameter = items.next()?;
            let count: usize = items.next()?.parse().ok()?;
            let impls = (0..count)
                .map(|_| items.next().map(str::to_text))
                .collect::<Option<Vec<_>>>()?;
            by_parameter.insert(parameter.to_text(), impls);
        }
        out.insert(method.to_text(), by_parameter);
    }
    Some(out)
}

/// **What this build links against, and what has been described**
/// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D1): the struct, how a
/// build reads it and what it gives a program's packages are
/// `ProjectMembersForeign` in `tools/project_members.nika` (P4b).
pub use nikaia_compiler::project_members::ProjectMembersForeign as Foreign;

/// What a build of `root` is at its boundary
/// (`project_members_foreign_of`, P4b).
pub fn foreign_of(root: &Path) -> Foreign {
    block_on(project_members::project_members_foreign_of(
        root,
        &Manifests::default(),
        &ForeignHost,
    ))
}

/// **What `tools/project_members.nika` asks of the compiler at a build's
/// foreign boundary** (P4b): SHA-256, and the ledger's reading and merging.
struct ForeignHost;

impl ProjectMembersForeignHost for ForeignHost {
    fn read_beside(&self, path: &Path) -> Option<Ledger> {
        crate::contracts::read_beside(path)
    }

    fn empty_ledger(&self) -> Ledger {
        crate::ledger_columns::ledger_empty()
    }

    fn crate_root(&self, root: &Path, name: &str) -> Option<PathBuf> {
        crate::describe::crate_root(root, name)
    }
}

/// **`std`'s ledger and every described crate's, in one**
/// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D1). A described
/// boundary is a library boundary: the analyses ask a ledger what a callee
/// takes, hands back, pauses on and keeps, and where the callee is foreign
/// the answer comes from the file the reader was told to write.
///
/// **`std` wins a collision**, and the reason it can be decided in one line
/// is that there is nothing to decide yet: a description's names carry the
/// crate word in front of them, `std`'s carry a module's, and no manifest in
/// this repository declares a crate whose word is one of `std`'s modules.
/// The day one does, that is a refusal to write and not a silence to keep —
/// issue #100 carries it.
///
/// **`std`'s own where nothing is described**, lent rather than copied: every
/// unit asks for it.
pub fn foreign_library(foreign: &Foreign) -> Result<std::borrow::Cow<'static, Ledger>> {
    if foreign.over_std.types.is_empty()
        && foreign.over_std.functions.is_empty()
        && nikaia_compiler::ledger_ops::nothing_described(&foreign.descriptions)
    {
        return Ok(std::borrow::Cow::Borrowed(crate::build_state::std_ledger()));
    }
    let mut library = base_library(foreign);
    // The descriptions' entries, traits and recorded impls (ADR-rust-traits-v1,
    // ADR-associated-types-v1 D6): `ledger_ops.nika`.
    nikaia_compiler::ledger_ops::described_into(&mut library, &foreign.descriptions);
    Ok(std::borrow::Cow::Owned(library))
}

/// **`std`'s ledger with what `[package] described` names over it** (#1976,
/// owner 2026-11-17): a described name wins a collision with `std`'s, as
/// `lower-std` checks the toolchain's packages. `std`'s alone where the
/// manifest names no ledger.
pub fn base_library(foreign: &Foreign) -> Ledger {
    let mut library = crate::contracts::std_library();
    library.types.extend(foreign.over_std.types.clone());
    library.functions.extend(foreign.over_std.functions.clone());
    library
}

/// No build switch reaches this: the verdict of every rule is a property of
/// the program (ADR-005 §1 Group B), and a program is built once for every
/// `user-pool` (ADR-threads-v3 D1).
/// **What a build knows that one unit does not**, handed to the check together.
///
/// Two facts, and both are about the *build* rather than about the file being
/// checked — what the manifest links against and what was described beside it
/// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D1), and what a callee
/// has newly gained since the ledger committed beside it
/// ([ADR-308](../../docs/specification/adr/adr-308.md) D11). Neither can be read
/// from a `Parsed`, and neither belongs to it.
///
/// **One argument and not two**, because they arrive together and for the same
/// reason: the day a third fact about the build is needed, it goes here rather
/// than onto a signature that is already long enough to be read wrong.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub foreign: &'a Foreign,
    pub newly: &'a check::Newly,
    /// **What this build may read while it builds**
    /// ([ADR-310](../../docs/specification/adr/adr-310.md)).
    ///
    /// The fourth fact, and it belongs beside the other three for the reason
    /// the doc above gives: it is about the *build* rather than about a file,
    /// no ledger can carry it, and it binds the whole build — a dependency's
    /// `asset("…")` is checked against the list of the build that is running,
    /// never against anything the dependency ships (D6).
    pub reads: &'a crate::assets::Reads,
    /// **Every file of the program being built.**
    ///
    /// The third fact this carries, and the one that had to be a `Parsed`
    /// rather than a column: a `comptime` calling across a file boundary needs
    /// the callee's **body**, and a ledger records what a caller has to know
    /// about a function it cannot see the body of. Each file owns the interner
    /// its symbols resolve in, so the AST travels rather than the items.
    pub beside: &'a [&'a crate::parser::Parsed],
    /// **The packages whose own `tests/` this program is in** (ADR-testing-v1 D14):
    /// a name of theirs that is not `pub` is reachable from it.
    pub tested: &'a BTreeSet<String>,
    /// **What the program's own units read alike, made once for all of
    /// them** (#2685, #3110), for an own unit checked against
    /// `checking.promised`; `None` where each check works it out itself.
    pub package: Option<&'a check::PackageFacts<'a>>,
    /// What the bounds walks of the program's own units read alike
    /// (`Checking::alike`), for a unit checked against `checking.promised`.
    pub alike: Option<&'a crate::BoundsAlike>,
}

#[allow(clippy::too_many_arguments)]
pub fn check(
    parsed: &crate::parser::Parsed,
    own: &Ledger,
    modules: &BTreeSet<String>,
    around: Around<'_>,
    path: &Path,
    source: &str,
    refuted_claims: &str,
    unproved_claims: &str,
    unproved_checks: &str,
    raw_sinks: &str,
    allow: &[String],
    package: &str,
    building_a_library: bool,
    // The build's word for each path a `use` of the file writes (`Unit::paths`).
    paths: &BTreeMap<String, String>,
    // The target whose library exports only what touches memory (ADR-284 D36).
    memory_only: Option<String>,
    // Where the walk's facts go, for an emitter that would ask the same.
    facts_out: Option<&mut Option<nikaia_compiler::check_facts::CheckFacts>>,
    // The unit's check, where it was asked already (#727).
    before: Option<check::Checked>,
) -> Result<String> {
    let Around {
        foreign,
        newly,
        beside,
        reads,
        tested,
        package: package_facts,
        alike,
    } = around;
    let host = CheckHost {
        parsed,
        beside,
        own,
        library: foreign_library(foreign)?,
        // A described crate is a package by the spelling rule, which is what
        // `modules` is: a set of words that appear in front of a `::` and are
        // not `std`'s ([`Foreign::packages`]).
        modules: foreign.packages(modules),
        newly,
        reads,
        foreign,
        tested,
        package_facts,
        alike,
        // A check made without its steps is made again (ADR-check-walk-v1 D1).
        before: std::cell::RefCell::new(before.filter(|_| !crate::proofs::walks_asked())),
        facts: std::cell::RefCell::new(None),
        methods: std::cell::RefCell::new(BTreeMap::new()),
        violations: std::cell::RefCell::new(Vec::new()),
    };
    let said = project_check::project_check_check(
        &host,
        &path.display().to_text(),
        source,
        refuted_claims,
        unproved_claims,
        unproved_checks,
        raw_sinks,
        allow,
        package,
        building_a_library,
        memory_only.as_deref(),
        paths,
        &parsed.aliases,
    );
    let facts = host.facts.into_inner();
    if let (Some(out), Some(facts)) = (facts_out, facts) {
        *out = Some(facts);
    }
    match said.refused {
        // A refusal and not a failure of this compiler, so it leaves without a
        // backtrace: the diagnostics have already said everything, and this is
        // the tally (`diagnostics::Refused`).
        Some(tally) => Err(diagnostics::refuse(tally)),
        None => Ok(said.warnings),
    }
}

/// What `project_check_check` asks of the compiler (`tools/project_check.nika`):
/// the walks over one unit, which stay Rust, and the renderer.
struct CheckHost<'a> {
    parsed: &'a crate::parser::Parsed,
    beside: &'a [&'a crate::parser::Parsed],
    own: &'a Ledger,
    library: std::borrow::Cow<'static, Ledger>,
    modules: BTreeSet<String>,
    newly: &'a check::Newly,
    reads: &'a assets::Reads,
    foreign: &'a Foreign,
    /// The packages whose own `tests/` the unit is a program of (ADR-testing-v1 D14).
    tested: &'a BTreeSet<String>,
    /// The package's facts made once for its own units (#2685, #3110).
    package_facts: Option<&'a check::PackageFacts<'a>>,
    /// What the bounds walks of those units read alike (#5048).
    alike: Option<&'a crate::BoundsAlike>,
    /// The check asked already with these inputs (#727), taken once.
    before: std::cell::RefCell<Option<check::Checked>>,
    /// The walk's facts, for the caller's `facts_out`.
    facts: std::cell::RefCell<Option<nikaia_compiler::check_facts::CheckFacts>>,
    /// What the walk saw each function call, for `sync::check`.
    methods: std::cell::RefCell<BTreeMap<String, nikaia_compiler::check_state::CheckMethodCalls>>,
    /// What `sync::check` found, named by index on the Nikaia side.
    violations: std::cell::RefCell<Vec<nikaia_compiler::sync::Violation>>,
}

impl project_check::ProjectCheckHost for CheckHost<'_> {
    fn check_against(&self) -> Vec<nikaia_compiler::check_state::CheckFinding> {
        let before = self.before.borrow_mut().take();
        let checked = before.unwrap_or_else(|| {
            check::check_against_in(
                self.parsed,
                self.beside,
                self.own,
                &self.library,
                &self.modules,
                self.newly,
                self.reads,
                self.package_facts,
            )
        });
        *self.facts.borrow_mut() = Some(checked.facts);
        *self.methods.borrow_mut() = checked.methods;
        checked.findings
    }

    fn adjusted(
        &self,
        walked: &[nikaia_compiler::check_state::CheckFinding],
    ) -> Vec<nikaia_compiler::check_state::CheckFinding> {
        match &*self.facts.borrow() {
            Some(facts) => project_check::project_check_adjusted(
                walked.iter().cloned().collect(),
                facts,
                self.foreign.within_std,
                self.tested,
            ),
            None => walked.iter().cloned().collect(),
        }
    }

    fn unproved_checks(
        &self,
        source: &str,
        refuses: bool,
    ) -> Vec<nikaia_compiler::check_state::CheckFinding> {
        match &*self.facts.borrow() {
            Some(facts) => crate::bounds_report::unproved(
                self.parsed,
                self.beside,
                source,
                facts,
                self.own,
                &self.library,
                self.alike,
                refuses,
            ),
            None => Vec::new(),
        }
    }

    // What the check's walk recorded, handed through as it is
    // (ADR-pointers-v1 D10, ADR-platform-layer-v1): the key is Nikaia's.
    fn pointer_operations(&self) -> Vec<nikaia_compiler::check_state::CheckFinding> {
        match &*self.facts.borrow() {
            Some(facts) => facts.pointer_operations_found(),
            None => Vec::new(),
        }
    }

    fn foreign_check(&self) -> Vec<nikaia_compiler::check_state::CheckFinding> {
        let mut found = crate::foreign::check(
            self.parsed,
            &self.foreign.declared,
            &self.foreign.described,
            &self.foreign.moved,
        );
        found.extend(crate::foreign::own_rust(self.parsed, &self.foreign.own));
        // A trait of a described crate its description lacks (ADR-rust-traits-v1 D2).
        found.extend(nikaia_compiler::foreign::foreign_traits_refused(
            &self.parsed.program,
            &self.parsed.interner,
            &self.foreign.declared,
            &self.foreign.described,
            &self.foreign.descriptions,
        ));
        found
    }

    fn memory_only(&self, triple: &str) -> Vec<nikaia_compiler::check_state::CheckFinding> {
        nikaia_compiler::ext_memory_only(
            &self.parsed.view(),
            self.own,
            &self.library,
            &mut |expr: &crate::ast::Expr| crate::emit::literal_expressions(self.parsed, expr),
            triple,
        )
    }

    fn sync_violations(&self) -> i64 {
        let violations = crate::ledger_columns::sync_check(
            self.parsed,
            self.own,
            &self.library,
            &self.methods.borrow(),
        );
        let count = violations.len() as i64;
        *self.violations.borrow_mut() = violations;
        count
    }

    fn render_sync_violation(&self, at: i64, path: &str, source: &str) -> String {
        diagnostics::render_sync_violation(&self.violations.borrow()[at as usize], path, source)
    }

    fn render_finding_in(
        &self,
        finding: &nikaia_compiler::check_state::CheckFinding,
        path: &str,
        lines: &[String],
    ) -> String {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        diagnostics::render_finding_in(finding, path, &lines)
    }

    fn in_the_wrapper(&self) -> bool {
        std::env::var_os(WRAPPER_MARKER).is_some() || WARNED.with(|warned| warned.get())
    }

    fn eprint(&self, text: &str) {
        // `nikaia lsp` keeps the findings as data instead (#1347).
        if !diagnostics::is_collecting() {
            say(text);
        }
    }
}

/// **What each function has newly gained in its `throws` set** since the
/// ledger committed beside it ([ADR-308](../../docs/specification/adr/adr-308.md)
/// D1).
///
/// The ledger records `throws` as a **set** ([ADR-023](../../docs/specification/adr/adr-023.md)
/// D1), so a callee that gains a failure is a set that gained a member — and
/// every `catch` over that callee now receives something it did not when it was
/// written. D1 asks for a line naming each of them; this is the half that
/// answers *which errors*.
///
/// **Three things answer *nothing gained*, and each is right rather than
/// cheap.** A build with no committed ledger beside it has nothing to compare,
/// and a first build is not a change. A ledger that does not parse is not an
/// answer (`ADR-100` D3's rule one file over). And a function the committed
/// ledger does not name is **new**, so nothing was ever written against its
/// set — a new function's whole set is not a set that grew.
fn newly(root: &Path, inferred: &Ledger) -> check::Newly {
    let Some(committed) = std::fs::read_to_string(root.join("nikaia.contracts"))
        .ok()
        .and_then(|text| nikaia_compiler::ledger::read(&text).ok())
    else {
        return check::Newly::new();
    };
    check::Newly {
        thrown: project_check::project_check_gained(&committed, inferred),
        keeps: keeps_that_moved(&committed, inferred),
        keepers: Default::default(),
    }
}

/// **The parameters whose `keeps` changed**
/// ([ADR-297](../../docs/specification/adr/adr-297.md) D12): kept now and not
/// before, or kept before and only read now. A parameter the old signature
/// does not have is **new** rather than moved, as a new function's set is not
/// a set that grew. Whether the type's teardown does anything is the checker's
/// question, which has both ledgers.
fn keeps_that_moved(committed: &Ledger, inferred: &Ledger) -> BTreeMap<String, Vec<check::Kept>> {
    project_check::project_check_keeps_that_moved(committed, inferred)
        .into_iter()
        .map(|(name, moved)| {
            let moved = moved
                .into_iter()
                .map(|kept| check::Kept {
                    param: kept.param,
                    now: kept.now,
                    ty: kept.ty,
                })
                .collect();
            (name, moved)
        })
        .collect()
}

/// **Write `nikaia.proofs`, or - under `--locked` - check that it did not
/// need to change** ([ADR-270](../../docs/specification/adr/adr-270.md) D21,
/// D22): every question the build asked has an entry that checks, and every
/// entry is one a question asked, so the file cannot rot. Nothing to do where
/// the lowering asked nothing - a cache hit, a file outside a project.
/// `dependency`: the build lowers this package as another's dependency
/// (#4401), and checks its book as a cache.
pub fn write_proofs(
    root: &Path,
    book: Option<&crate::proofs::Book>,
    locked: bool,
    dependency: bool,
) -> Result<()> {
    let Some(book) = book else {
        return Ok(());
    };
    block_on(project_write::project_write_proofs(
        root, book, locked, dependency, &mut whole,
    ))
    .map_err(write_refusal)
}

/// A file written whole and only where it changed
/// (`comptime_run::write_if_changed`), as `project_write.nika` takes it: what
/// failed, or `None`.
fn whole(path: &Path, text: &str) -> Option<String> {
    crate::comptime_run::write_if_changed(path, text).err()
}

/// `project_write.nika`'s refusal as the error it was before the move (C1): a
/// statement about the build is a refusal, anything else a failure.
fn write_refusal(thrown: nikaia_std::error::Thrown<ProjectWriteRefusal>) -> anyhow::Error {
    written(thrown.split().0)
}

fn written(refusal: ProjectWriteRefusal) -> anyhow::Error {
    match refusal {
        ProjectWriteRefusal::Refused(why) => diagnostics::refuse(why),
        ProjectWriteRefusal::Failed(why) => anyhow!(why),
    }
}

/// Write the ledger, or - under `--locked` - check that it did not need
/// writing.
///
/// The determinism guarantee (13.5) is what lets this compare bytes rather than
/// meanings: the same sources and the same compiler produce the same file, so a
/// difference is a change in a contract and never in the formatting.
pub fn write_ledger(path: &Path, ledger: &str, locked: bool) -> Result<()> {
    block_on(project_write::project_write_ledger(
        path, ledger, locked, &mut whole,
    ))
    .map_err(write_refusal)
}

/// `--locked`'s refusal of a `nikaia.lock` that holds an old record of
/// `unit` (#5833).
fn refuse_stale_unit(path: &Path, unit: &str) -> Result<()> {
    project_write::project_write_locked_unit(path, unit).map_err(write_refusal)
}

/// Which of the three explanations a run was asked for
/// ([ADR-292](../../docs/specification/adr/adr-292.md) D2,
/// [ADR-037](../../docs/specification/adr/adr-037.md) D8,
/// [ADR-010](../../docs/specification/adr/adr-010.md) D7).
///
/// They exist because these analyses **cannot be asked for** - there is no way to
/// request the cheaper reference count, the overlap or the faster hash; every
/// fallback is enumerated instead. `--sharing`'s own help says why that is only
/// fair if the fallbacks can be asked about, *"and this is the asking"*.
///
/// So they have to reach a real program, and a person with a real program builds
/// it with `nikaia build`. They were on the single-file path only, which is
/// exactly where the asking is not done.
#[derive(Debug, Clone, Copy, Default)]
pub struct Explain {
    pub overlaps: bool,
    pub sharing: bool,
    /// [ADR-tether-v1](../../docs/specification/adr/adr-tether-v1.md) D4's inverse tool:
    /// inspection rather than assertion.
    pub tethers: bool,
    pub trust: bool,
    /// [ADR-304](../../docs/specification/adr/adr-304.md) D9's report: what a
    /// `T::fields` loop was unrolled to, for the types actually used.
    pub comptime: bool,
    /// [ADR-contracts-v1](../../docs/specification/adr/adr-contracts-v1.md) D6's report: every
    /// `assert`, and whether it was proved, refuted or left to run time.
    pub asserts: bool,
    /// #389's report: every index and operation whose check the optimizations
    /// may drop, and whether it was.
    pub bounds: bool,
    /// ADR-races-v1 D8's list: the streams tasks write whole lines of in any
    /// order, which `nikaia test` compares as a multiset of lines.
    pub order_free: bool,
    /// ADR-races-v1 D6's `--races`: every place tasks meet; what it keeps
    /// is [`RACES_ASKED`].
    pub races: bool,
    /// #3666's report: each syntax construct a file uses, with its line.
    pub constructs: bool,
    /// #4762's report: where a function works in the memory of the value it
    /// consumes, and why where it does not (ADR-views-v5 D39).
    pub reuse: bool,
    /// ADR-termination-v1 D4's report: every loop and recursion, and whether
    /// a measure shows it ends.
    pub terminates: bool,
    /// Its addition of 2026-12-22: every function's recursion depth, by class.
    pub stack: bool,
    /// ADR-check-walk-v1's `check --walk`: the steps of the check itself, so
    /// it is no report made before it ([`Explain::asked`]). Where they go is
    /// [`WALK_FOLDER`].
    pub walk: bool,
    /// ADR-check-tree-v1's `check --tree`: the files' syntax trees as read,
    /// into [`TREE_FOLDER`].
    pub tree: bool,
}

/// What `--races` keeps, as `project_check_races` reads it: set once by the
/// command line, which `Explain` cannot hold and stay `Copy`.
pub static RACES_ASKED: std::sync::OnceLock<std::string::String> = std::sync::OnceLock::new();

/// The folder `check --walk` writes into: set once by the command line, as
/// [`RACES_ASKED`] is.
pub static WALK_FOLDER: std::sync::OnceLock<std::string::String> = std::sync::OnceLock::new();

/// The folder `check --tree` writes into: set as [`WALK_FOLDER`] is.
pub static TREE_FOLDER: std::sync::OnceLock<std::string::String> = std::sync::OnceLock::new();

/// **`--kani` was asked** (#2721, `Settings::kani`): each test program
/// `nikaia test` builds is asked for it too, and built alone.
static KANI_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether `--kani` was asked of this process.
pub(crate) fn kani_asked() -> bool {
    KANI_ASKED.load(std::sync::atomic::Ordering::Relaxed)
}

impl Explain {
    /// Where the checker's walks go, `None` where they were not asked for.
    fn walk_folder(self) -> Option<&'static str> {
        self.walk
            .then(|| WALK_FOLDER.get().map_or("", |folder| folder.as_str()))
    }

    pub fn asked(&self) -> bool {
        self.comptime || !self.kinds().is_empty()
    }

    /// The per-unit reports asked for, in the order they are printed in:
    /// `project_check_explain_kinds`.
    fn kinds(&self) -> Vec<String> {
        project_check::project_check_explain_kinds(
            self.overlaps,
            self.sharing,
            self.tethers,
            self.asserts,
            self.bounds,
            self.trust,
            self.order_free,
            self.constructs,
            self.reuse,
            self.terminates,
            self.stack,
            self.races
                .then(|| RACES_ASKED.get().map_or("", |asked| asked.as_str())),
        )
    }
}

/// Print the explanations a run asked for, over every file of the package.
///
/// **Against the package's own ledger and not each file's**, which is the
/// difference from the single-file path doing this three times: `sync`, the touch
/// sets and the sharing classes are whole-program facts (ADR-288, ADR-292), and a
/// report built from one file's inferences would answer a different question from
/// the one the build answers.
///
/// The file name is printed where there is more than one, because a slot key
/// (`zaehle::counts`) does not say which file it is in - one namespace or not.
pub fn explain(
    program: &modules::Program,
    settings: &Settings,
    want: Explain,
    reads: &assets::Reads,
) -> Result<()> {
    explain_keeping(program, settings, want, reads).map(|_| ())
}

/// [`explain`], and **the checks `--bounds` ran** for the program's own
/// units, by their place (#727): asked as the build asks them (the keepers
/// it reads, each question placed in its file), so that the build's check
/// of such a unit is this one, taken rather than asked again.
pub fn explain_keeping(
    program: &modules::Program,
    settings: &Settings,
    want: Explain,
    reads: &assets::Reads,
) -> Result<BTreeMap<usize, check::Checked>> {
    if !want.asked() {
        return Ok(BTreeMap::new());
    }
    let kinds = want.kinds();
    let mut newly = check::Newly::new();
    newly.keepers = program.keepers.clone();
    // **Each unit's tethers ahead, on every core** (#3112): a unit's report
    // reads the program and its own walk and nothing another unit's report
    // wrote, so the units are walked in parallel and printed in their order.
    let tethers = match kinds.iter().any(|kind| kind == "tethers") {
        true => {
            let mut order: Vec<i64> = (0..program.units.len() as i64).collect();
            order.sort_by_key(|at| {
                std::cmp::Reverse(program.units[*at as usize].parsed.program.items.len())
            });
            // **What the units read, made once for all of them** (#2685,
            // #3110): without it each unit's walk reads every file again.
            let library = check::propagation_library(&program.described);
            let units: Vec<&crate::parser::Parsed> =
                program.units.iter().map(|unit| &unit.parsed).collect();
            let facts = check::PackageFacts::of(&units, &program.contracts, &library);
            crate::proofs::in_parallel(&order, |at| {
                tethers_report(program, reads, at as usize, facts.as_ref())
            })
        }
        false => Vec::new(),
    };
    let sharing = match kinds.iter().any(|kind| kind == "sharing") {
        true => {
            let units: Vec<&crate::parser::Parsed> =
                program.units.iter().map(|unit| &unit.parsed).collect();
            modules::PackageSharing::of(
                program,
                &units,
                reads,
                &modules::OnceTables::of(program),
                settings.build.crossings_are_possible(),
            )
        }
        false => modules::PackageSharing::default(),
    };
    // **Whole-program reports, made once** (ADR-termination-v1, #1577): over
    // the program's own files; another package's functions are a library's.
    let recursion = match want.terminates || want.stack {
        true => recursion_reports(program, reads, &newly, [want.terminates, want.stack]),
        false => crate::RecursionReports::none(),
    };
    let host = ExplainHost {
        program,
        settings,
        reads,
        sharing,
        library: crate::build_state::std_ledger(),
        newly,
        kept: RefCell::new(BTreeMap::new()),
        tethers,
        recursion,
    };
    // A failed write of the report is an error (ADR-392).
    project_check::project_check_explain(&host, want.comptime, &kinds)
        .map_err(|error| anyhow!("{error}"))?;
    Ok(host.kept.into_inner())
}

/// What `project_check_explain` asks of the compiler: the reports, which stay
/// Rust, over the program's units by index.
struct ExplainHost<'a> {
    program: &'a modules::Program,
    settings: &'a Settings,
    reads: &'a assets::Reads,
    library: &'static Ledger,
    /// The contracts that moved, as the build's check reads them: no
    /// contract, the program's keepers.
    newly: check::Newly,
    /// What `--bounds` checked of each own unit, for the build (#727).
    kept: RefCell<BTreeMap<usize, check::Checked>>,
    /// What each package's files agree on, for `--sharing` (#5602).
    sharing: modules::PackageSharing,
    /// Each unit's `--tethers` report, made ahead in parallel (#3112).
    tethers: Vec<String>,
    /// Each unit's `--terminates` and `--stack` reports, made ahead.
    recursion: crate::RecursionReports,
}

/// The check's walk of unit `at`, the other units beside it.
fn propagation_of(
    program: &modules::Program,
    reads: &assets::Reads,
    at: usize,
    package: Option<&check::PackageFacts>,
) -> nikaia_compiler::check_facts::CheckFacts {
    crate::check::propagation_against_in(
        &program.units[at].parsed,
        &program
            .units
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| &other.parsed)
            .collect::<Vec<_>>(),
        &program.contracts,
        &program.described,
        reads,
        package,
    )
}

/// `--terminates` and `--stack` of the program's own units, the text of each
/// by its place; a dependency's is empty.
fn recursion_reports(
    program: &modules::Program,
    reads: &assets::Reads,
    newly: &check::Newly,
    asked: [bool; 2],
) -> crate::RecursionReports {
    let own: Vec<usize> = (0..program.units.len())
        .filter(|at| program.units[*at].package.is_none())
        .collect();
    let units: Vec<&crate::parser::Parsed> =
        program.units.iter().map(|unit| &unit.parsed).collect();
    let order: Vec<i64> = (0..own.len() as i64).collect();
    let checked = crate::proofs::in_parallel(&order, |k| {
        check::check_against(
            units[own[k as usize]],
            &units,
            &program.contracts,
            crate::build_state::std_ledger(),
            &BTreeSet::new(),
            newly,
            reads,
        )
    });
    let said = crate::recursion_report::reports(
        &own.iter().map(|at| units[*at]).collect::<Vec<_>>(),
        &own.iter()
            .map(|at| program.units[*at].source.as_str())
            .collect::<Vec<_>>(),
        &own.iter()
            .map(|at| program.units[*at].path.display().to_text())
            .collect::<Vec<_>>(),
        &checked,
        &program.contracts,
        crate::build_state::std_ledger(),
        asked,
    );
    let own: Vec<i64> = own.into_iter().map(|at| at as i64).collect();
    said.placed(&own, units.len() as i64)
}

/// `--tethers` of unit `at`: what the analysis solved, then each give and
/// each reuse the check's walk narrated (ADR-text-representation-v2 D35, #2514).
fn tethers_report(
    program: &modules::Program,
    reads: &assets::Reads,
    at: usize,
    package: Option<&check::PackageFacts>,
) -> String {
    let unit = &program.units[at];
    crate::ledger_columns::tether_report(
        &unit.parsed,
        &program.contracts,
        crate::build_state::std_ledger(),
    ) + &nikaia_compiler::tether::reuses_report(
        &propagation_of(program, reads, at, package).narrated,
        &unit.source,
        &unit.path.display().to_text(),
    )
}

impl ExplainHost<'_> {
    /// The check's walk of unit `at`, the other units beside it.
    fn propagation(&self, at: usize) -> nikaia_compiler::check_facts::CheckFacts {
        propagation_of(self.program, self.reads, at, None)
    }
}

impl project_check::ProjectCheckExplainHost for ExplainHost<'_> {
    fn units(&self) -> i64 {
        self.program.units.len() as i64
    }

    fn unit_path(&self, at: i64) -> String {
        self.program.units[at as usize].path.display().to_text()
    }

    fn unrolling_facts(&self, at: i64) -> nikaia_compiler::check_facts::CheckFacts {
        let beside: Vec<&crate::parser::Parsed> =
            self.program.units.iter().map(|unit| &unit.parsed).collect();
        // **`Reads::none()`**, because what is reported is which types a
        // function was **used with**, and no file a build reads changes that.
        // Handing it a real allowlist would run a grammar to answer a question
        // about call sites
        // ([ADR-grammar-build-time-v1](../../../docs/specification/adr/adr-grammar-build-time-v1.md)).
        crate::check::propagation_against(
            beside[at as usize],
            &beside,
            &self.program.contracts,
            &crate::ledger_columns::ledger_empty(),
            &crate::assets::Reads::none(),
        )
    }

    fn explain_report(&self, kind: &str, at: i64) -> String {
        let (program, settings, library) = (self.program, self.settings, self.library);
        let unit = &program.units[at as usize];
        match kind {
            // The tasks `async` forms start (ADR-async-v7 D32).
            "overlaps" => {
                let tasks = crate::emit::task_report(
                    &unit.parsed,
                    &unit.source,
                    settings.build,
                    &program.contracts,
                );
                if tasks.is_empty() {
                    "this program starts no task.\n".into()
                } else {
                    tasks
                }
            }
            "sharing" => crate::ledger_columns::sharing_report_beside(
                &unit.parsed,
                &program.contracts,
                library,
                settings.build.crossings_are_possible(),
                // Which handovers duplicate a handle is the check's (ADR-312
                // D2, #1502); an explanation runs before it, so it asks the
                // check's walk the emitter asks.
                Some(&self.propagation(at as usize)),
                self.sharing
                    .outside(&unit.package)
                    .unwrap_or(&BTreeSet::new()),
            ),
            // The constructs the parser read (#3666); the walk is Nikaia's.
            "constructs" => nikaia_compiler::constructs_report(
                &unit.parsed.program,
                &unit.parsed.expr_spans,
                &unit.source,
            ),
            // What the check's walk recorded, handed through as it is
            // (ADR-views-v5 D39, ADR-platform-layer-v1).
            "reuse" => nikaia_compiler::reuse_report(
                &unit.parsed.view(),
                &program.contracts,
                &self.propagation(at as usize),
                &unit.source,
                unit.path.display().to_text(),
            ),
            // Made ahead, on every core (#3112).
            "tethers" => self.tethers[at as usize].clone(),
            "terminates" => self.recursion.terminates[at as usize].clone(),
            "stack" => self.recursion.stack[at as usize].clone(),
            // What the check's walk recorded, handed through as it is
            // (ADR-races-v1 D8, ADR-platform-layer-v1).
            "order-free" => self.propagation(at as usize).order_free_report(),
            // ADR-races-v1 D6: the rows the check's walk recorded, with their
            // lines and module; the filter and the format are Nikaia's.
            "races" => self.propagation(at as usize).races_rows(
                &unit.source,
                &unit.path.display().to_text(),
                &String::from(
                    unit.path
                        .file_stem()
                        .map_or(std::borrow::Cow::Borrowed(""), |stem| {
                            stem.to_string_lossy()
                        })
                        .as_ref(),
                ),
            ),
            "asserts" => crate::check::claims_report(
                &unit.parsed,
                &unit.source,
                &unit.path.display().to_text(),
                &program
                    .units
                    .iter()
                    .map(|unit| &unit.parsed)
                    .collect::<Vec<_>>(),
                &program
                    .units
                    .iter()
                    .enumerate()
                    .filter(|(k, u)| *k != at as usize && u.package == unit.package)
                    .map(|(_, u)| &u.parsed)
                    .collect::<Vec<_>>(),
                &program.contracts,
                library,
                self.reads,
                settings.words.unproved_claims != "warn",
                // **Red and green only on a terminal**, and never where
                // `NO_COLOR` is set (Part III, `--asserts`).
                std::env::var_os("NO_COLOR").is_none()
                    && std::io::IsTerminal::is_terminal(&std::io::stdout()),
                settings.build.prove_through_loops,
            ),
            "bounds" => {
                let report = || {
                    crate::bounds_report::report_keeping(
                        &unit.parsed,
                        &program
                            .units
                            .iter()
                            .enumerate()
                            .filter(|(k, u)| *k != at as usize && u.package == unit.package)
                            .map(|(_, u)| &u.parsed)
                            .collect::<Vec<_>>(),
                        &program
                            .units
                            .iter()
                            .map(|unit| &unit.parsed)
                            .collect::<Vec<_>>(),
                        self.reads,
                        &self.newly,
                        &unit.source,
                        &unit.path.display().to_text(),
                        &program.contracts,
                        library,
                        settings.build.bounds,
                        settings.build.overflow,
                        settings.build.prove_through_loops,
                        settings.words.unproved_claims == "warn",
                    )
                };
                // An own unit's questions are placed in its file, as the
                // build's check places them (`proofs::for_unit`).
                if unit.foreign() {
                    return report().0;
                }
                let (said, checked) = crate::proofs::in_file(&unit.path, &unit.source, report);
                self.kept.borrow_mut().insert(at as usize, checked);
                said
            }
            // The program's `[trust]` opens the report (ADR-trust-v1 D5); the
            // raw sinks the build allows close it (ADR-raw-sinks-1 D10).
            "trust" => {
                nikaia_compiler::trust::render_trust(&settings.words.trust)
                    + &crate::trust::trust_render_with_escapes(
                        &{
                            let package = program
                                .units
                                .iter()
                                .filter(|u| u.package == unit.package)
                                .map(|u| &u.parsed)
                                .collect::<Vec<_>>();
                            let own = package
                                .iter()
                                .position(|p| std::ptr::eq(*p, &unit.parsed))
                                .map_or(-1, |at| at as i64);
                            crate::trust::trust_analyse_in(&package, own, library)
                        },
                        &unit.parsed,
                        library,
                        &unit.path.display().to_text(),
                        &unit.source,
                    )
                    + &nikaia_compiler::trust::render_allowed(&settings.words.allow)
                    // Each pointer operation and their number (ADR-pointers-v1
                    // D10), as the check's walk recorded them.
                    + &self.propagation(at as usize).pointer_operations_report(
                        &unit.source,
                        &unit.path.display().to_text(),
                        unit.package.as_deref().unwrap_or(""),
                        project_check::project_check_pointers_allowed(
                            &settings.words.allow,
                            unit.package.as_deref().unwrap_or(""),
                        ),
                    )
            }
            other => unreachable!("no `--explain` report `{other}`"),
        }
    }
}

/// A project: its root, its manifest, and the switches this build resolved.
#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub settings: Settings,
    /// **The warnings were said already** (#481): `nikaia run` with a file
    /// lowers it where it stands first, so its findings name the file the
    /// author wrote, and the build of the copy then keeps them to itself.
    pub warned: bool,
    /// **The file a loose `nikaia run` was given** (#510): the build is of a
    /// copy in the cache, and a message the language below raised about it is
    /// said against the file the author wrote, not the copy's path.
    pub written: Option<PathBuf>,
    /// **Which of `nikaia test`'s builds this is** (ADR-testing-v1 D3): the test
    /// build and the program, each at each setting asked for. They differ in
    /// what is lowered and in the switches, so in one place each would make
    /// the others stale and Cargo would build all of them again every run;
    /// each keeps a directory and a name of its own instead. `None` for a
    /// plain build, which keeps `target/nikaia/` as it is.
    pub variant: Option<String>,
}

thread_local! {
    /// Set while a build lowers what [`Project::warned`] said already.
    static WARNED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set while a build lowers the copy [`Project::written`] names: the entry
    /// it lowers is said under that file's name (#510).
    static SHOWN_AS: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Set while a build lowers a member whose `nikaia.proofs` it writes or,
    /// under `--locked`, checks after (#1569): only a lowering with settled
    /// proofs is recorded in the cache then.
    static PROOFS_WRITTEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set while a build lowers a member that is not its entry, with the
    /// entry's settings (ADR-270 D23, #4231): the member's `nikaia.proofs`
    /// keeps what it held besides what this lowering asks.
    static AS_DEPENDENCY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The file the entry lowered now is a copy of, where it is one.
pub(crate) fn shown_as() -> Option<String> {
    SHOWN_AS.with(|cell| cell.borrow().clone())
}

/// **Whether the member lowered now has its `nikaia.proofs` written after**
/// (or checked, under `--locked`): a walk the user cache kept is then taken
/// only where the book holds every answer it asked (ADR-prover-loops-v1 D19).
pub fn proofs_written() -> bool {
    PROOFS_WRITTEN.with(|written| written.get())
}

impl Project {
    /// Find the project governing `start` and read its manifest.
    ///
    /// The walk to the root is `Layout::resolve`'s - the same one the build
    /// cache uses - so a build and the cache entries it writes can never
    /// disagree about which project a file belongs to.
    pub fn open(start: &Path, target: Option<&str>) -> Result<Project> {
        // `Layout::resolve` searches from an input file's *parent*, so it is
        // handed the manifest's own path: the search then starts at `start`
        // itself, which is what "build the project I am standing in" means.
        let layout = Layout::resolve(&start.join("nikaia.toml"));
        if !layout.in_project {
            refuse!("{}", project_settings::project_settings_no_project(start));
        }

        let manifest = Manifest::read(&layout.root.join("nikaia.toml"))?;
        // ADR-303 D5 moved `cleanup-deadline` out of the manifest. The key is
        // still accepted, and the note is what keeps the move from being
        // silent - a manifest whose setting stopped being read without saying
        // so is the mistake `[build]`'s unknown-key check already exists for.
        for note in manifest.notes() {
            say(&format!("note: {note}\n"));
        }
        let settings = Settings::resolve(&manifest, target)?;
        if let Some(missing) = settings.build.target.unbuildable(settings.library()) {
            refuse!(
                "{}",
                project_settings::project_settings_unbuildable(
                    settings.build.target.triple(),
                    &missing
                )
            );
        }

        Ok(Project {
            root: layout.root,
            manifest,
            settings,
            warned: false,
            written: None,
            variant: None,
        })
    }

    /// `src/main.nika` (Part III 13.1).
    pub fn entry(&self) -> PathBuf {
        self.root.join(ENTRY)
    }

    /// Where the generated `Cargo.toml` goes. Under `target/`, because it is
    /// build output: it is regenerated from `nikaia.toml` on every build and
    /// editing it would be editing something the next build overwrites.
    pub fn build_dir(&self) -> PathBuf {
        project_settings::project_settings_build_dir(&self.root, self.variant.as_deref())
    }

    /// `target/nikaia/`, or a directory under it of the [`Self::variant`]'s.
    fn own_dir(&self) -> PathBuf {
        project_settings::project_settings_own_dir(&self.root, self.variant.as_deref())
    }

    /// Where the emitted Rust goes - **outside** [`Self::build_dir`], and that
    /// is not tidiness. Cargo lists the files of a path package to decide
    /// whether it is fresh, so a generated source inside the package would make
    /// the package dirty the moment it was written, and every build would
    /// recompile.
    pub fn gen_dir(&self) -> PathBuf {
        project_settings::project_settings_gen_dir(&self.root, self.variant.as_deref())
    }

    /// **The switches, as a file Cargo can see** (ADR-021 D5).
    ///
    /// A build switch is not a source, so nothing Cargo watches changes when
    /// one does — and the lowering happens inside the `rustc` wrapper, which
    /// Cargo runs only for a package it thinks is stale. So flipping
    /// `reentrancy-check` in `nikaia.toml` left the package fresh and the
    /// binary at the **old** setting, silently: the cache had the switch as a
    /// dimension (D5) and nothing ever got as far as asking it.
    ///
    /// This is the third member of the same family as the two freshness traps
    /// the project build already carries, and it takes the same answer: give
    /// Cargo a file. The driver writes the resolved switches here before
    /// `cargo` runs, and the wrapper puts it into the dependency file beside
    /// the `.nika` sources — so a switch that changed is an input that changed.
    ///
    /// Under `target/` and outside [`Self::build_dir`], for [`Self::gen_dir`]'s
    /// reason: a file *inside* the path package would make it dirty on every
    /// build rather than on a changed one.
    pub fn switches_path(&self) -> PathBuf {
        project_settings::project_settings_switches_path(&self.root, self.variant.as_deref())
    }

    /// The ledger, in the project root (Part III 13.5).
    pub fn ledger_path(&self) -> PathBuf {
        project_settings::project_settings_ledger_path(&self.root)
    }

    /// The packages this project depends on by path - see [`packages_of`].
    pub fn packages(&self) -> Result<Vec<modules::Dependency>> {
        packages_of(&self.manifest, &self.root, true, self.settings.words.tests)
    }

    /// The same packages, read again without the note about an ignored
    /// `[build]`: the build's own read says it, and a second read (the test
    /// list, the translation of the backend's messages, `--explain`) would
    /// say it once more per pass.
    pub fn packages_quiet(&self) -> Result<Vec<modules::Dependency>> {
        packages_of(&self.manifest, &self.root, false, self.settings.words.tests)
    }

    /// Every package of this build, the entry first - see [`members_of`].
    pub fn members(&self) -> Result<Vec<Member>> {
        members_of(&self.manifest, &self.root, self.settings.words.tests)
    }

    /// One member's `nikaia.toml` translated (ADR-002 D1).
    ///
    /// `rust` is that package as this build lowered it, and it decides which of
    /// the compiler's own runtime crates the generated crate declares - a
    /// package that names none of them depends on nothing and builds in a
    /// second.
    ///
    /// `kind` is what puts the entry package's `fn main` in a binary and every
    /// package under it in a library beside it
    /// ([ADR-286](../../docs/specification/adr/adr-286.md) D19).
    fn cargo_member(&self, member: &Member, rust: &str, kind: CrateKind) -> Result<CargoProject> {
        let mut dependencies = runtime_dependencies(rust, &self.settings.build)?;
        for (dependency, value) in member.manifest.dependencies() {
            // **A package already lowered into a crate** is that crate,
            // linked under the key its files `use`, and generated as none
            // (ADR-toolchain-package-reach-v1 D1, D3).
            if let (Dependency::Path(path), Some(named)) =
                (value, member.manifest.dependency_crate(dependency))
            {
                let at = canonical(&member.root.join(path));
                dependencies.insert(
                    dependency.as_str().to_string(),
                    toml::Value::Table(lowered_crate(&at, &named)?),
                );
                continue;
            }
            match value {
                // The whole point of D1: whatever the author wrote reaches
                // Cargo, and Cargo resolves and links it as it would for any
                // Rust project - **narrowed by one key**
                // ([ADR-286](../../docs/specification/adr/adr-286.md) D17). A
                // relative `path` is resolved against `nikaia.toml` and written
                // absolute; `version`, `git`, `tag`, `features` and the rest
                // still travel untouched.
                Dependency::Rust(value) => {
                    dependencies
                        .insert(dependency.as_str().to_string(), rooted(value, &member.root));
                }
                // **Cargo's renaming form** (ADR-286 D20): the package is named
                // by its identity, the key is the name *this* crate uses for
                // it. So two packages that both want the key `c` are in two
                // different crates and never meet, and one package reached
                // through two parents is one crate - which is ADR-286 D15 rule 3
                // holding because Cargo already works that way.
                // **A package by version is a path once Cargo has fetched it**
                // (ADR-286 D25): the walk resolved it to where it landed, and
                // it is a member of this workspace like any other package.
                Dependency::Path(_) | Dependency::Nikaia(_) => {
                    let root = match value {
                        Dependency::Path(path) => canonical(&member.root.join(path)),
                        _ => member
                            .dependencies
                            .iter()
                            .find(|found| found.name == *dependency)
                            .map(|found| canonical(&found.root))
                            .ok_or_else(|| anyhow!("`{dependency}` was not resolved"))?,
                    };
                    let named = self.crate_named(&root)?;
                    let mut table = toml::value::Table::new();
                    table.insert(
                        "package".to_string(),
                        toml::Value::String(named.as_str().to_string()),
                    );
                    // Beside this member, under the generated build directory:
                    // every crate of the build is written there, one directory
                    // each, named by the same name.
                    table.insert(
                        "path".to_string(),
                        toml::Value::String(std::format!("../{named}")),
                    );
                    dependencies.insert(dependency.as_str().to_string(), toml::Value::Table(table));
                }
            }
        }
        // **An official package a `use` took in** (ADR-338 D3): resolved by
        // the walk and named by no `[dependencies]` entry, so the same
        // renaming form names it here.
        // A directory of the project is no crate (ADR-286 D38).
        for taken in member.dependencies.iter().filter(|taken| !taken.inside) {
            if member.manifest.dependencies().contains_key(&taken.name) {
                continue;
            }
            let named = self.crate_named(&canonical(&taken.root))?;
            let mut table = toml::value::Table::new();
            table.insert(
                "package".to_string(),
                toml::Value::String(named.as_str().to_string()),
            );
            table.insert(
                "path".to_string(),
                toml::Value::String(std::format!("../{named}")),
            );
            dependencies.insert(taken.name.as_str().to_string(), toml::Value::Table(table));
        }

        // `project_settings_runtime_trace`: the feature `trace` a program with
        // a `grammar` declares.
        let names: Vec<String> = dependencies.keys().map(|name| name.to_text()).collect();
        let trace = project_settings::project_settings_runtime_trace(&names);
        let mut features = BTreeMap::new();
        if !trace.is_empty() {
            features.insert(
                "trace".to_string(),
                trace.iter().map(|on| on.as_str().to_string()).collect(),
            );
        }

        Ok(CargoProject {
            package: Package {
                name: member.name.as_str().to_string(),
                version: member.manifest.package_version().to_string(),
                // What the emitter writes, and what the tests compile it as.
                edition: "2024".to_string(),
                // ADR-288 D27: the floor the lowering needs, from one constant
                // in the emitter.
                rust_version: Some(crate::emit::RUST_FLOOR.to_string()),
            },
            kind,
            // A `[lib] name` has to be an identifier; a package name does not.
            // Cargo does this same replacement for a lib it names itself.
            //
            // **A program in the shared directory is named for its project as
            // well** (#495): Cargo puts it at `<target>/debug/<name>`, and two
            // projects of one name built there at once would replace each
            // other's. [`Self::own_copy`] gives it its own name back.
            bin_name: match kind {
                CrateKind::Bin => self.program_name(&member.name).into(),
                CrateKind::Lib | CrateKind::CLibrary => member.name.replace('-', "_"),
                // **A module is named for its project in the shared directory
                // too**: its file is `<name>.wasm` there whatever the project,
                // and tests building one of a name at once replaced each
                // other's. `project_drive_c_library` gives it its name back.
                CrateKind::WasmLibrary => self.program_name(&member.name).replace('-', "_"),
            },
            bin_path: member.entry.clone(),
            features,
            dependencies,
        })
    }

    /// **Whether `nikaia run` can compile this program without Cargo**
    /// (`crate::run_fast`): one package, depending on no crate, linking no
    /// library, built for this machine with the `dev` profile untouched and
    /// `std` as its default features build it - which is what the bundle it
    /// links against is. On Linux and macOS, where a path written into the
    /// program finds the library at run time. And where the user's Cargo
    /// configuration or the environment names no linker and no flags.
    fn runs_without_cargo(&self, members: &[Member], link_flags: &[String]) -> bool {
        cfg!(any(target_os = "linux", target_os = "macos"))
            && members.len() == 1
            && members[0].manifest.dependencies().is_empty()
            && link_flags.is_empty()
            && !self.settings.library()
            && Some(self.settings.build.target) == crate::emit::host_target()
            && self.settings.panic_strategy() == "unwind"
            && self.settings.build.reentrancy_check.is_on()
            // The bundle's `std` keeps no task records (ADR-tasks-view-v1).
            && !self.settings.build.task_view.is_on()
            // **The bundle holds the counting allocator** (#1844): a program
            // that skips its frees at exit declares its own, which Cargo builds.
            && !self.settings.build.skip_free_at_exit
            // **A CPU level is `std`'s too** (ADR-002 D6): the library this
            // path links was built at the baseline, so `--cpu` takes Cargo's.
            && self.settings.words.cpu.is_none()
            && self.manifest.codegen_for(&self.settings.words.target, self.settings.words.release).is_empty()
            // A trace is asked about the wrapper Cargo runs.
            && std::env::var_os(TRACE_VAR).is_none()
            // The user's linker and flags are applied by Cargo (#786).
            && !crate::run_fast::cargo_sets_linker_or_flags(self.settings.build.target.triple())
    }

    /// The generated workspace: one crate per Nikaia package
    /// ([ADR-286](../../docs/specification/adr/adr-286.md) D19).
    ///
    /// `rust` is each member as this build lowered it, in `members`' order.
    pub fn cargo_workspace(&self, members: &[Member], rust: &[String]) -> Result<Workspace> {
        let mut out = std::vec::Vec::new();
        for (at, member) in members.iter().enumerate() {
            // The entry package is the program; everything it reaches is a
            // library beside it.
            let kind = match (at, self.settings.library()) {
                (0, true) if self.settings.build.target.is_webassembly() => CrateKind::WasmLibrary,
                (0, true) => CrateKind::CLibrary,
                (0, false) => CrateKind::Bin,
                _ => CrateKind::Lib,
            };
            let rust = rust.get(at).map(String::as_str).unwrap_or("");
            out.push((
                member.name.as_str().to_string(),
                self.cargo_member(member, rust, kind)?,
            ));
        }

        let codegen = self
            .manifest
            .codegen_for(&self.settings.words.target, self.settings.words.release);
        Ok(Workspace {
            members: out,
            // One profile, because a Nikaia build has no dev/release division
            // to map onto: `[build.<target>]` is the project's single statement
            // about output size and speed, and `dev` is the profile Cargo uses
            // when nothing asks otherwise.
            profile_name: "dev".to_string(),
            profile: Profile {
                opt_level: codegen.get("opt-level").cloned(),
                lto: codegen.get("lto").cloned(),
                codegen_units: codegen.get("codegen-units").cloned(),
                incremental: codegen.get("incremental").cloned(),
                debug: codegen.get("debug").cloned(),
                panic: Some(self.settings.panic_strategy().into()),
            },
            std_tree: std::string::String::new(),
        })
    }

    /// What the package at `root` is called as a crate - its own `[package]
    /// name`, which is what every other crate of the build names it by (D2).
    fn crate_named(&self, root: &Path) -> Result<String> {
        let manifest = Manifest::read(&root.join("nikaia.toml"))?;
        Ok(manifest
            .package_name()
            .ok_or_else(|| refused!("{}", project_members::project_members_unnamed(root)))?
            .to_text())
    }

    /// What this build asked the code generator for, as the compiled-`std` cache
    /// keys it (ADR-002 D4).
    ///
    /// The same two sources the Cargo profile above is written from - the
    /// machine's `[build.<target>]` table and the panic strategy that follows
    /// from the machine - because it is exactly those that decide what `std`'s
    /// machine code looks like.
    fn codegen(&self) -> Codegen {
        Codegen::new(
            &self
                .manifest
                .codegen_for(&self.settings.words.target, self.settings.words.release),
            &self.settings.panic_strategy(),
        )
    }

    /// Build the project, or build and run it.
    ///
    /// The lowering happens twice and that is deliberate: **here**, so the
    /// checks and the ledger are the compiler's own output rather than
    /// something buried in a `cargo` subprocess, and again inside the wrapper,
    /// where it is what `rustc` is actually handed. Both go through [`lower`]
    /// and the second is a cache hit, so the work is done once even though the
    /// decision is made in two places.
    #[allow(clippy::too_many_arguments)]
    pub fn drive(
        &self,
        subcommand: &str,
        program_args: &[String],
        no_cache: bool,
        locked: bool,
        want: Explain,
        // **The list this build reads under** (ADR-310 D5), or `None` for D1.
        allowlist: Option<&Path>,
    ) -> Result<i32> {
        self.drive_to(subcommand, program_args, no_cache, locked, want, allowlist)
            .map(|(code, _)| code)
    }

    /// [`Project::drive`], handing back the binary the build made as well -
    /// which is what `nikaia test` runs, once per test.
    pub fn drive_to(
        &self,
        subcommand: &str,
        program_args: &[String],
        no_cache: bool,
        locked: bool,
        want: Explain,
        allowlist: Option<&Path>,
    ) -> Result<(i32, Option<PathBuf>)> {
        crate::proofs::set_locked(locked);
        // The steps and every decision between them are
        // `project_drive_drive_to` (`tools/project_drive.nika`); the program,
        // the lowering, the workspace and Cargo stay here, behind the host.
        let host = DriveHost {
            project: self,
            program_args,
            want,
            allowlist,
            members: RefCell::new(Vec::new()),
            kept: RefCell::new(BTreeMap::new()),
            failed: RefCell::new(None),
        };
        match nikaia_std::rt::exec::block_on(project_drive::project_drive_drive_to(
            &host, subcommand, no_cache, locked,
        )) {
            Ok(done) => Ok(done),
            Err(error) => Err(host.error(error)),
        }
    }

    /// Say what the backend said, against the `.nika` line it was about.
    ///
    /// Part III C.1's Iron Rule: an untranslated backend error reaching the user
    /// is a bug in this compiler. Until this existed the project build had no
    /// interception at all - `cargo`'s stderr *was* the user interface - so every
    /// class ADR-005 D7 enumerates, `E0277` among them since the structural
    /// `Send` check landed, arrived as Rust about `target/nikaia/gen/….rs`.
    ///
    /// **The position is translated and the text is not**, which is ADR-300's
    /// own choice and is honest for most of what arrives: the lowering is name
    /// for name (ADR-grammar-lowering-v1 D2), so "`xs` does not live long enough" is already a
    /// sentence about the Nikaia source and only its place was wrong. It is
    /// *not* honest for a trait-bound error, whose every noun is a Rust type the
    /// author did not write - and rewriting one into Nikaia vocabulary is a
    /// second question, recorded in ADR-005 D7 rather than answered here. What
    /// the frontend can decide about a crossing it now refuses itself, with
    /// `NK2501`/`NK2502` and Nikaia words.
    ///
    /// The map is rebuilt rather than carried: the lowering is deterministic, so
    /// a second one gives the same map (ADR-300), and this way the cost is paid
    /// only by a build the backend had something to say about.
    fn report(
        &self,
        messages: &str,
        entry_package: Option<&str>,
        allowlist: Option<&Path>,
        raw_path_checks: BTreeMap<usize, BTreeMap<i64, i64>>,
        map: Option<crate::emit::SourceMap>,
    ) -> Result<()> {
        if !project_drive::project_drive_backend_said(messages) {
            return Ok(());
        }

        // …and the same descriptions (ADR-rust-boundary-1 D20), for the same reason.
        let layout = Layout::resolve(&self.entry());
        let foreign = match layout.in_project {
            true => foreign_of(&layout.root),
            false => project_members::project_members_no_foreign(),
        };
        // **The map the build made or the cache kept** (#3756): the files
        // read are all this needs of the program, in the order the build read
        // them, test build included.
        let (map, sources, unit_paths): (crate::emit::SourceMap, Vec<String>, Vec<PathBuf>) =
            match map {
                Some(map) => {
                    let open = modules::Open::new();
                    let gathered = match self.settings.words.tests {
                        true => modules::Gathered::for_tests_open(
                            &self.entry(),
                            &self.packages_quiet()?,
                            true,
                            &open,
                        )?,
                        false => modules::Gathered::with_open(
                            &self.entry(),
                            &self.packages_quiet()?,
                            &open,
                        )?,
                    };
                    let sources = gathered.sources().into_iter().map(String::from).collect();
                    (map, sources, gathered.paths())
                }
                None => {
                    // **With the packages**, or a `use` line would be read
                    // against an empty set and the translation of somebody
                    // else's error would be a refusal of a program that is
                    // fine. **The program the build lowered**, test build
                    // included (ADR-testing-v1 D1): a test build's entry has its
                    // dispatcher, and a map rebuilt from the other program
                    // places a warning in the wrong file.
                    let mut program = match self.settings.words.tests {
                        true => modules::Program::read_for_tests(
                            &self.entry(),
                            &self.packages_quiet()?,
                            true,
                        )?,
                        false => {
                            modules::Program::read_with(&self.entry(), &self.packages_quiet()?)?
                        }
                    };
                    // **The same reads the build lowered under** (ADR-310,
                    // ADR-grammar-build-time-v1): this lowering has to be the
                    // lowering, or an item the build wrote a `const` for is
                    // refused here and the backend's message never arrives.
                    let reads = reads_for(&layout, allowlist)?;
                    program.described = std::sync::Arc::new(foreign.descriptions.clone());
                    // …and the same run-time checks of raw paths
                    // (ADR-raw-sinks-1), or every line after the first check
                    // is placed too far down.
                    program.raw_path_checks = raw_path_checks;
                    let lowered = program.emit_reading(self.settings.build, &reads)?;
                    let sources = program.sources().into_iter().map(String::from).collect();
                    let paths = program.units.iter().map(|unit| unit.path.clone()).collect();
                    (lowered.map, sources, paths)
                }
            };
        let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
        let entry = canonical(&self.entry());
        let paths: Vec<String> = unit_paths
            .iter()
            .map(|path| match &self.written {
                Some(written) if canonical(path) == entry => written.display().to_text(),
                _ => path.display().to_text(),
            })
            .collect();
        let generated = self.gen_dir().display().to_text();

        let mut translated: Vec<_> =
            diagnostics::translate_units(messages, &map, &sources, entry_package)
                .into_iter()
                .filter(diagnostics::is_about_the_program)
                .collect();
        // **A boundary mismatch is said as a stale ledger** (ADR-100 D6,
        // ADR-rust-boundary-1 D21): the packages this program depends on and the crates it
        // describes are where a ledger the lowering believed can disagree with
        // the code below it.
        let boundaries: Vec<diagnostics::Boundary> = self
            .packages_quiet()?
            .into_iter()
            .map(|package| diagnostics::Boundary {
                word: package.name,
                described: false,
                moved: Vec::new(),
            })
            .chain(foreign.described.iter().map(|word| diagnostics::Boundary {
                word: word.clone(),
                described: true,
                moved: foreign.moved.get(word).cloned().unwrap_or_default(),
            }))
            .collect();
        for diagnostic in &mut translated {
            let at = diagnostic.location.as_ref().map_or(0, |l| l.unit);
            diagnostics::a_stale_boundary(diagnostic, sources[at], &boundaries);
        }

        for diagnostic in &translated {
            let at = diagnostic.location.as_ref().map_or(0, |l| l.unit);
            say(&format!(
                "{}",
                diagnostics::render(diagnostic, &paths[at], sources[at], &generated)
            ));
        }

        // **The backend's own words, kept** (ADR-056 D2). Shown above because
        // the reader is being told this is not their mistake, and written here
        // because a bug report is made later and from a file.
        if let Some(log) = diagnostics::log_internal(&translated, &self.gen_dir()) {
            say(&format!(
                "note: the backend's own messages are in {}\n",
                log.display()
            ));
        }
        Ok(())
    }

    /// Where this project's `nikaia.lock` is: the same walk the cache and
    /// `Project::open` use, so the three never disagree about it.
    fn lock_path(&self) -> PathBuf {
        Layout::resolve(&self.root.join("nikaia.toml")).lock
    }
}

impl Project {
    /// The program's name for Cargo: `project_settings_program_name`.
    fn program_name(&self, package: &str) -> String {
        project_settings::project_settings_program_name(
            &self.root,
            self.variant.as_deref(),
            package.to_text(),
            &SettingsHost,
        )
    }

    /// What sets this project's program apart in the shared directory:
    /// `project_settings_root_tag`.
    fn root_tag(&self) -> String {
        project_settings::project_settings_root_tag(
            &self.root,
            self.variant.as_deref(),
            &SettingsHost,
        )
    }

    /// The program a build produced, under the project's own name in its
    /// `target/nikaia/bin/`: `project_settings_own_copy`, its refusal as an
    /// error.
    fn own_copy(&self, built: &Path) -> Result<PathBuf> {
        project_settings::project_settings_own_copy(
            &self.root,
            self.variant.as_deref(),
            built,
            &SettingsHost,
        )
        .map_err(refusal)
    }
}

/// The package's output tests, by name (`tools/project_tests.nika`).
pub fn output_tests(root: &Path) -> Result<Vec<OutputTest>> {
    block_on(project_tests::output_tests(root)).map_err(|e| anyhow!("{e}"))
}

/// **A directory of a test's own, removed when it goes**
/// ([ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md) D6), or **kept for
/// the next run** where it holds the lock of a place in the user cache
/// ([`Sandbox::kept`]).
struct Sandbox(PathBuf, Option<std::fs::File>);

impl Sandbox {
    fn new() -> Result<Sandbox> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static MADE: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nikaia-test-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        ));
        // A directory left by a run that was killed has this name only if the
        // process id came round again; what is in it is that run's, not ours.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("making a directory for a test at {}", dir.display()))?;
        Ok(Sandbox(dir, None))
    }

    /// **The place `name` in `places`, kept from one run to the next**
    /// (`project_tests_places`, #1750): a program built there again finds
    /// its build's record and starts no Cargo. Held by a lock without
    /// waiting; a place another run holds is not shared, a new directory is
    /// made instead.
    fn kept(places: &Path, name: &str) -> Result<Sandbox> {
        orchestrator::cache::use_entry(places);
        let dir = places.join(name);
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("making a directory for a test at {}", dir.display()))?;
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(places.join(format!("{name}.lock")))
            .with_context(|| format!("locking {}", dir.display()))?;
        if !orchestrator::cache::lock_exclusive(&lock) {
            return Sandbox::new();
        }
        Ok(Sandbox(dir, Some(lock)))
    }
}

/// **What `nikaia test` hands each program it starts**
/// ([ADR-program-path-1](../../docs/specification/adr/adr-program-path-1.md)
/// D3): this `nikaia` as `env::current_exe`, and `main` - the test's own
/// file, or the package's entry point for a `test` block and an output test -
/// as `env::current_main`; and the package's runtime configuration
/// ([`runtime_file_var`]).
fn test_launch_vars(main: &Path, setting: &str) -> Vec<(&'static str, std::ffi::OsString)> {
    let mut vars = vec![
        (nikaia_std::env::MAIN_VAR, main.as_os_str().to_os_string()),
        runtime_file_var(main),
        seed_var(),
    ];
    if let Ok(exe) = std::env::current_exe() {
        vars.push((nikaia_std::env::EXE_VAR, exe.into_os_string()));
    }
    if let Some(config) = one_thread_config(setting) {
        vars.push((
            nikaia_std::rt::config::PATH_VAR,
            config.as_os_str().to_os_string(),
        ));
    }
    vars
}

/// **The runtime configuration of a program that stands in as `main`**
/// ([ADR-303](../../docs/specification/adr/adr-303.md) D5): the file beside
/// the `nikaia.toml` of the package `main` is in, else beside `main`. Its
/// executable lies in the build cache, where nobody puts one.
fn runtime_file_var(main: &Path) -> (&'static str, std::ffi::OsString) {
    (
        nikaia_std::env::RUNTIME_FILE_VAR,
        Layout::resolve(main)
            .root
            .join(nikaia_std::rt::config::FILE)
            .into_os_string(),
    )
}

/// **The seed a test's own builds read `std` from** (`sysroot_seed_var`,
/// #3240): this run's own cache, where it compiled `std` for the tests, or
/// the seed this run was handed (`sysroot_seed_handed`, #3238).
fn seed_var() -> (&'static str, std::ffi::OsString) {
    use nikaia_compiler::sysroot_cache::{sysroot_seed_handed, sysroot_seed_var};
    static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let name = NAME.get_or_init(sysroot_seed_var);
    let seed = sysroot_seed_handed(&Layout::user_cache_dir());
    (name.as_str(), seed.into_os_string())
}

/// **The `user-pool` a test runs at** (ADR-threads-v3 D2): at `1`, a
/// runtime configuration that asks for one thread, written once per process;
/// at `default`, none, so the runtime's own default holds.
fn one_thread_config(setting: &str) -> Option<&'static Path> {
    static ONE: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    if setting != "1" {
        return None;
    }
    ONE.get_or_init(|| {
        let path =
            std::env::temp_dir().join(format!("nikaia-user-pool-1-{}.toml", std::process::id()));
        std::fs::write(&path, "user-pool = 1\n").ok().map(|()| path)
    })
    .as_deref()
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if self.1.is_none() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// Run a built program with its arguments and its standard input, in `dir`,
/// with `own` as the directory `fs::scratch` makes its directories in
/// ([ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md) D10), and `main` as the
/// file it stands in as (`env::current_main`, ADR-program-path-1 D3).
fn outcome_of(
    binary: &Path,
    args: &[String],
    stdin: &[u8],
    dir: &Path,
    own: &Path,
    main: &Path,
    setting: &str,
) -> Result<std::process::Output> {
    use std::io::Write;
    let mut child = std::process::Command::new(binary)
        .current_dir(dir)
        .env(nikaia_std::fs::TEST_DIR_VAR, own)
        .envs(test_launch_vars(main, setting))
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .with_context(|| format!("running {}", binary.display()))?;
    if let Some(mut input) = child.stdin.take() {
        // A program that stops reading early closes the pipe, which is its
        // business and not a failure of the run.
        let _ = input.write_all(stdin);
    }
    child
        .wait_with_output()
        .with_context(|| format!("running {}", binary.display()))
}

/// What `nikaia test` runs: the package's `test` blocks, against the test
/// build, and its output tests, against the program - each built once
/// (ADR-threads-v3 D1) and run at each setting asked for.
pub struct Suite<'a> {
    pub tests: &'a [modules::TestCase],
    /// The test build, beside each setting, where there are blocks.
    pub test_builds: &'a [(String, PathBuf)],
    pub outputs: &'a [OutputTest],
    /// The program, beside each setting, where there are output tests.
    pub programs: &'a [(String, PathBuf)],
    pub root: &'a Path,
    /// The test programs, `tests/NAME.nika` (ADR-testing-v1 D5).
    pub programs_of_their_own: &'a [ProgramTest],
    /// The `user-pool` settings each runs at: `1`, `default` (ADR-threads-v3 D2).
    pub settings: &'a [String],
    /// `--bless` ([ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md) D8).
    pub bless: bool,
    /// `--bless-stderr`: a missing `NAME.stderr` is made too.
    pub bless_stderr: bool,
    /// `--known`: the test programs are the known defects, and the ones that
    /// pass move into `tests/` (`project_tests_promote_known`).
    pub known: bool,
    /// `--details`: under `--known`, the whole report of each that fails.
    pub details: bool,
    /// `--run-all`: no test's last run is taken (#5402, #5454).
    pub run_all: bool,
    /// The tests whose last run was taken at every setting.
    pub taken: std::cell::Cell<i64>,
}

impl Suite<'_> {
    /// Whether every test runs, whatever it did last.
    fn anew(&self) -> bool {
        self.bless || self.bless_stderr || self.run_all || self.known || kani_asked()
    }
}

/// **Run each test in a process and a directory of its own, and say how each
/// went** ([ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md) D1, D3, D4;
/// [ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md)): the loop over the
/// tests and settings is `project_tests_run` (`tools/project_tests.nika`),
/// the runs stay here behind [`TestsHost`]. A failing test does not stop the
/// others; the failures are reported by `project_tests_report_failures`.
pub fn run_tests(suite: &Suite<'_>) -> Result<i32> {
    let total = suite.tests.len() + suite.outputs.len() + suite.programs_of_their_own.len();
    let blocks: Vec<(String, PathBuf, i64, i64)> = suite
        .tests
        .iter()
        .map(|test| {
            (
                test.title.clone(),
                test.path.clone(),
                test.line as i64,
                test.number as i64,
            )
        })
        .collect();
    let host = TestsHost {
        suite,
        failed: RefCell::new(None),
    };
    let kept = project_tests::project_tests_places(&Layout::user_cache_dir(), suite.root);
    let runs = (!suite.anew()).then(|| kept.join("runs"));
    let (failed, taken) = match block_on(project_tests::project_tests_run(
        &host,
        &blocks,
        suite.test_builds,
        suite.outputs,
        suite.programs,
        suite.programs_of_their_own.len() as i64,
        suite.root,
        runs.as_deref(),
        suite.bless,
        suite.bless_stderr,
    )) {
        Ok(done) => done,
        Err(error) => {
            return Err(host
                .failed
                .into_inner()
                .unwrap_or_else(|| anyhow!("{error}")));
        }
    };
    // A failed write of the report is an error (ADR-392).
    block_on(project_tests::project_tests_finish(
        suite.root,
        total as i64,
        suite.programs_of_their_own,
        &failed,
        suite.known,
        suite.details,
        suite.taken.get() + taken,
    ))
    .map_err(|error| anyhow!("{error}"))
}

/// What `project_tests_run` asks of the compiler: the suite, and the error of
/// a run that failed, kept to be handed back unchanged.
struct TestsHost<'a> {
    suite: &'a Suite<'a>,
    failed: RefCell<Option<anyhow::Error>>,
}

impl TestsHost<'_> {
    /// `result` for the Nikaia side, its error kept to be handed back.
    fn held<T>(&self, result: Result<T>) -> HostResult<T> {
        result.map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }
}

/// A test process's exit code, as `project_tests.nika` reads it: -1 where it
/// has none (a signal ended it). The Nikaia side tells a stop (101) from
/// another bad end (#1260).
fn exit_code(status: &std::process::ExitStatus) -> i64 {
    status.code().map_or(-1, i64::from)
}

impl project_tests::ProjectTestsHost for TestsHost<'_> {
    fn block_outcome(&self, setting: &str, binary: &Path, k: i64) -> HostResult<Outcome> {
        // In the package's directory, as Go's tests run in theirs, so a test
        // reads what the package holds; what it writes goes under
        // `fs::scratch()`, inside `own`.
        self.held((|| {
            let own = Sandbox::new()?;
            let out = outcome_of(
                binary,
                &[k.to_text()],
                &[],
                self.suite.root,
                &own.0,
                &self.suite.root.join(ENTRY),
                setting,
            )?;
            Ok(project_tests::project_tests_block_outcome(
                exit_code(&out.status),
                out.stdout.into(),
                String::from_utf8_lossy(&out.stderr),
            ))
        })())
    }

    fn output_outcome(
        &self,
        setting: &str,
        binary: &Path,
        output: &OutputTest,
    ) -> HostResult<Outcome> {
        self.held((|| {
            let own = Sandbox::new()?;
            if let Some(inputs) = &output.inputs {
                block_on(project_tests::copy_into(inputs, &own.0)).map_err(|e| anyhow!("{e}"))?;
            }
            let out = outcome_of(
                binary,
                &output.args,
                &output.stdin,
                &own.0,
                &own.0,
                &self.suite.root.join(ENTRY),
                setting,
            )?;
            Ok(block_on(project_tests::project_tests_output_outcome(
                output,
                &own.0,
                exit_code(&out.status),
                out.stdout.into(),
                String::from_utf8_lossy(&out.stderr),
            )))
        })())
    }

    fn program_failures(
        &self,
        bless: bool,
        stderr: bool,
    ) -> HostResult<Vec<project_tests::ProjectTestsFailed>> {
        let mut failed = Vec::new();
        let ran = run_program_tests(self.suite, |program, outcomes| {
            let done = block_on(project_tests::project_tests_program_done(
                program, outcomes, bless, stderr,
            ))
            .map_err(|e| anyhow!("{e}"))?;
            failed.extend(done);
            Ok(())
        });
        self.held(ran.map(|()| failed))
    }
}

/// The variable that sets how many test programs build and run at once; `1`
/// runs them one after another.
const TEST_JOBS_VAR: &str = "NIKAIA_TEST_JOBS";

/// **The test programs, on workers of their own** (as many as
/// [`TEST_JOBS_VAR`] says, else as the machine has cores), each program in a
/// place per setting kept from one run to the next ([`Sandbox::kept`],
/// [`run_program_test`], #1750). `done` is called on this thread with each
/// program's outcomes at every setting, **in the order of the programs**,
/// whichever finished first: what is printed is the same as one after
/// another. An error stops the workers from taking more and is returned once
/// the programs before it are done.
fn run_program_tests<'a>(
    suite: &Suite<'a>,
    mut done: impl FnMut(&'a ProgramTest, Vec<(String, Outcome)>) -> Result<()>,
) -> Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let (programs, root, settings) = (suite.programs_of_their_own, suite.root, suite.settings);
    let jobs = std::env::var(TEST_JOBS_VAR)
        .ok()
        .and_then(|jobs| jobs.trim().parse::<usize>().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
        .clamp(1, programs.len().max(1));
    // **A place per program and setting, and one per setting's batches,
    // kept from one run to the next** (`project_tests_places`, #1750).
    let kept = project_tests::project_tests_places(&Layout::user_cache_dir(), root);
    let kept = &kept;
    // **One build per setting for the programs** (`project_tests_batches`);
    // not at `--bless`, which keeps what a build says beside each program.
    // The builds run on a thread of their own, one after the other (the
    // settings share Cargo's target directory and its lock), while the
    // workers already make the reports; a worker waits for a setting's build
    // only when it runs a program at that setting.
    //
    // **What the programs did last is asked first** (#5402): their keys once
    // per run, then per setting the runs that still stand, before the batches
    // are formed, so these hold only what must run.
    let shared = Sandbox::kept(kept, "programs")?;
    let runs = kept.join("runs");
    let keyed: std::sync::OnceLock<BTreeMap<String, String>> = std::sync::OnceLock::new();
    let batch_places = (0..settings.len())
        .map(|k| Sandbox::kept(kept, &format!("batches-{k}")))
        .collect::<Result<Vec<_>>>()?;
    let batches: Vec<
        std::sync::OnceLock<
            std::result::Result<Option<project_tests::ProjectTestsSetting>, String>,
        >,
    > = settings
        .iter()
        .map(|_| std::sync::OnceLock::new())
        .collect();
    let batches = &batches;
    // **The longest first** (`project_tests_order`): the run ends with its
    // last program, so a long one started last is the run's tail.
    let times = project_tests::project_tests_times_file(&Layout::user_cache_dir(), root);
    let order = block_on(project_tests::project_tests_order(programs, &times));
    let order = &order;
    // **The program `std` before the first timer** (`project_tests_warm_up`,
    // #1955): a program that starts `nikaia run` finds it built.
    let first = settings.first().map_or("default", String::as_str);
    warm_program_std(programs, first, &Sandbox::kept(kept, "warm-up")?.0)?;
    let next = AtomicUsize::new(0);
    let (send, receive) = std::sync::mpsc::channel();
    let mut ran = Vec::new();
    let run = std::thread::scope(|scope| {
        let next = &next;
        let batch_places = &batch_places;
        let (shared, runs, keyed) = (&shared.0, &runs, &keyed);
        let blessing = suite.bless || suite.bless_stderr;
        let anew = suite.anew();
        scope.spawn(move || {
            for ((setting, place), slot) in settings.iter().zip(batch_places).zip(batches) {
                let found = if blessing {
                    Ok(None)
                } else {
                    build_program_batches(programs, root, setting, &place.0, shared, runs, || {
                        if keyed.get().is_none() {
                            let keys = if anew {
                                BTreeMap::new()
                            } else {
                                program_keys(programs, root, shared)?
                            };
                            let _ = keyed.set(keys);
                        }
                        Ok(keyed.get().expect("set above"))
                    })
                    .map_err(|error| format!("{error:#}"))
                };
                if found.is_err() {
                    next.store(programs.len(), Ordering::SeqCst);
                }
                let _ = slot.set(found);
            }
        });
        for _ in 0..jobs {
            let send = send.clone();
            scope.spawn(move || {
                while let Some(&k) = order.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let k = k as usize;
                    let program = &programs[k];
                    // Its time without the waits for the builds.
                    let started = std::time::Instant::now();
                    let mut waited = std::time::Duration::ZERO;
                    let place = (0..settings.len().max(1))
                        .map(|s| Sandbox::kept(kept, &format!("{s}-{}", program.name)))
                        .collect::<Result<Vec<_>>>();
                    let mut taken = !settings.is_empty();
                    // The reports once per program, not once per setting.
                    let outcomes = place.and_then(|place| {
                        program_reports(program, root, &place[0].0).and_then(|reports| {
                            settings
                                .iter()
                                .zip(place)
                                .zip(batches)
                                .map(|((setting, place), batch)| {
                                    let waiting = std::time::Instant::now();
                                    let batch = batch.wait();
                                    waited += waiting.elapsed();
                                    let batch = batch.as_ref().map_err(|e| anyhow!("{e}"))?;
                                    if let Some(kept) = batch
                                        .as_ref()
                                        .and_then(|batch| batch.taken.get(&program.name))
                                    {
                                        let outcome = project_tests::project_tests_taken_outcome(
                                            program, kept, &reports,
                                        );
                                        return Ok((setting.clone(), outcome));
                                    }
                                    taken = false;
                                    let batched = batch
                                        .as_ref()
                                        .and_then(|batch| batch.batched.get(&program.name));
                                    let keeping = keyed.get().and_then(|keys| {
                                        project_tests::project_tests_keeping(
                                            &program.name,
                                            setting,
                                            shared,
                                            runs,
                                            keys,
                                        )
                                    });
                                    run_program_test(
                                        program, root, setting, &place.0, batched, &reports,
                                        keeping,
                                    )
                                    .map(|outcome| (setting.clone(), outcome))
                                })
                                .collect::<Result<Vec<_>>>()
                        })
                    });
                    let millis = started.elapsed().saturating_sub(waited).as_millis() as i64;
                    if send.send((k, millis, taken, outcomes)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(send);
        let mut finished = BTreeMap::new();
        let mut shown = 0;
        for (k, millis, taken, outcomes) in receive {
            // The time of a run that did not happen is no run time.
            if taken {
                suite.taken.set(suite.taken.get() + 1);
            } else {
                ran.push((programs[k].name.to_string(), millis));
            }
            finished.insert(k, outcomes);
            while let Some(outcomes) = finished.remove(&shown) {
                let reported = outcomes.and_then(|outcomes| done(&programs[shown], outcomes));
                if reported.is_err() {
                    next.store(programs.len(), Ordering::SeqCst);
                    return reported;
                }
                shown += 1;
            }
        }
        // A failed build stops the programs before they start; it is the error.
        for batch in batches {
            if let Some(Err(error)) = batch.get() {
                return Err(anyhow!("{error}"));
            }
        }
        Ok(())
    });
    block_on(project_tests::project_tests_remember(&times, &ran));
    run
}

/// The warm-up of the program `std` in OWN (`project_tests_warm_up`).
fn warm_program_std(programs: &[ProgramTest], setting: &str, own: &Path) -> Result<()> {
    let host = ProgramHost {
        exe: std::env::current_exe().context("finding this compiler")?,
        failed: RefCell::new(None),
    };
    block_on(project_tests::project_tests_warm_up(
        &host, programs, setting, own,
    ))
    .map_err(|error| {
        host.failed
            .into_inner()
            .unwrap_or_else(|| anyhow!("{error}"))
    })
}

/// The keys of the PROGRAMS' last runs, made in SHARED (`project_tests_keys`).
fn program_keys(
    programs: &[ProgramTest],
    root: &Path,
    shared: &Path,
) -> Result<BTreeMap<String, String>> {
    let host = ProgramHost {
        exe: std::env::current_exe().context("finding this compiler")?,
        failed: RefCell::new(None),
    };
    block_on(project_tests::project_tests_keys(
        &host, programs, root, shared,
    ))
    .map_err(|error| {
        host.failed
            .into_inner()
            .unwrap_or_else(|| anyhow!("{error}"))
    })
}

/// The one build per SETTING of the PROGRAMS (`project_tests_batches`), but
/// those whose last run in RUNS is taken by the KEYS.
fn build_program_batches<'k>(
    programs: &[ProgramTest],
    root: &Path,
    setting: &str,
    place: &Path,
    shared: &Path,
    runs: &Path,
    keys: impl FnOnce() -> Result<&'k BTreeMap<String, String>>,
) -> Result<Option<project_tests::ProjectTestsSetting>> {
    let keys = keys()?;
    // The crate `cargo kani` checks is one program's (#2721).
    if kani_asked() {
        return Ok(None);
    }
    let host = ProgramHost {
        exe: std::env::current_exe().context("finding this compiler")?,
        failed: RefCell::new(None),
    };
    let found = block_on(project_tests::project_tests_setting(
        &host, programs, root, setting, place, shared, runs, keys,
    ));
    match found {
        Ok(found) => Ok(Some(found)),
        Err(error) => Err(host
            .failed
            .into_inner()
            .unwrap_or_else(|| anyhow!("{error}"))),
    }
}

/// The package's known defects, `tests/known/NAME.nika`, by name
/// (`project_tests_known`).
pub fn known_tests(root: &Path) -> Result<Vec<ProgramTest>> {
    block_on(project_tests::project_tests_known(root)).map_err(|e| anyhow!("{e}"))
}

/// The package's test programs, by name (`tools/project_tests.nika`).
/// A `.bounds` or `.loops.bounds` with no test program beside it is an error
/// (#1069), as an expectation nothing would check.
pub fn program_tests(root: &Path) -> Result<Vec<ProgramTest>> {
    if let Some(stray) = project_tests::project_tests_stray_bounds(root).first() {
        return Err(anyhow!(
            "tests/{stray}: there is no test program beside it to report on"
        ));
    }
    block_on(project_tests::program_tests(root)).map_err(|e| anyhow!("{e}"))
}

/// **Build and run one test program** in its own package and directory,
/// `own` kept for this program and setting from one run to the next:
/// `project_tests_program_test` (`tools/project_tests.nika`), the processes
/// it starts behind [`ProgramHost`].
fn run_program_test(
    test: &ProgramTest,
    root: &Path,
    setting: &str,
    own: &Path,
    batched: Option<&project_tests::ProjectTestsBatched>,
    reports: &project_tests::ProjectTestsReports,
    keeping: Option<project_tests::ProjectTestsKeeping>,
) -> Result<Outcome> {
    let host = ProgramHost {
        exe: std::env::current_exe().context("finding this compiler")?,
        failed: RefCell::new(None),
    };
    match block_on(project_tests::project_tests_program_test(
        &host,
        test,
        root,
        setting,
        own,
        batched,
        reports,
        keeping.as_ref(),
    )) {
        Ok(outcome) => Ok(outcome),
        Err(error) => Err(host
            .failed
            .into_inner()
            .unwrap_or_else(|| anyhow!("{error}"))),
    }
}

/// `project_tests_reports` (`tools/project_tests.nika`): the `--bounds` and
/// `--asserts` reports of one test program, checked once in `own`.
fn program_reports(
    test: &ProgramTest,
    root: &Path,
    own: &Path,
) -> Result<project_tests::ProjectTestsReports> {
    let host = ProgramHost {
        exe: std::env::current_exe().context("finding this compiler")?,
        failed: RefCell::new(None),
    };
    match block_on(project_tests::project_tests_reports(&host, test, root, own)) {
        Ok(outcome) => Ok(outcome),
        Err(error) => Err(host
            .failed
            .into_inner()
            .unwrap_or_else(|| anyhow!("{error}"))),
    }
}

/// What `project_tests_program_test` asks of the compiler: this compiler's
/// path, and the error of a run that failed, kept to be handed back unchanged.
struct ProgramHost {
    exe: PathBuf,
    failed: RefCell<Option<anyhow::Error>>,
}

impl ProgramHost {
    /// `result` for the Nikaia side, its error kept to be handed back.
    fn held<T>(&self, result: Result<T>) -> HostResult<T> {
        result.map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }

    /// `program` run in `dir` with `stdin` on its standard input (none where
    /// it is empty) and no `CARGO_TARGET_DIR`, as `command` has it set up.
    /// Where `within` is more than zero, it runs in a process group of its
    /// own, and after that many seconds the whole group is killed - the
    /// program and every process it started, which would otherwise hold its
    /// pipes open - and the run says it timed out (#1672). The group ends with
    /// this compiler too, killed included: a guard process ends it then
    /// (`child_usage::cap::guard_group`, #1919).
    ///
    /// Where `processes` is more than zero, the program and every process it
    /// starts may hold that many tasks (`child_usage::cap::Cap`): a fork past
    /// it fails, and the run says it was `capped` where the cap can tell. When
    /// the program ends, whatever it left running in its group or its cap is
    /// ended before its pipes are read to their end, so a process left
    /// behind neither outlives the test nor holds the runner (#1919).
    fn ran(
        &self,
        program: &Path,
        mut command: std::process::Command,
        dir: &Path,
        stdin: &[u8],
        within: i64,
        processes: i64,
    ) -> Result<project_tests::ProjectTestsRan> {
        use std::io::Write;
        use std::sync::atomic::{AtomicBool, Ordering};
        command
            .current_dir(dir)
            .env_remove("CARGO_TARGET_DIR")
            .stdin(if stdin.is_empty() {
                std::process::Stdio::null()
            } else {
                std::process::Stdio::piped()
            })
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(unix)]
        if within > 0 {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let cap = child_usage::cap::Cap::new(u32::try_from(processes.max(0)).unwrap_or(u32::MAX));
        cap.apply(&mut command);
        let expired = std::sync::Arc::new(AtomicBool::new(false));
        let out = command
            .spawn()
            .and_then(|mut child| {
                let guard = (within > 0)
                    .then(|| child_usage::cap::guard_group(child.id(), cap.cgroup()).ok())
                    .flatten();
                // Written beside the wait, so a program that prints before
                // it reads does not fill its pipe and stop; one that stops
                // reading early closes the pipe, which is its business.
                let mut input = child.stdin.take();
                let given = stdin.to_vec();
                let writing = std::thread::spawn(move || {
                    if let Some(input) = input.as_mut() {
                        let _ = input.write_all(&given);
                    }
                });
                let watchdog = (within > 0).then(|| {
                    let (done, wake) = std::sync::mpsc::channel::<()>();
                    let pid = child.id();
                    let expired = expired.clone();
                    let limit = std::time::Duration::from_secs(within.unsigned_abs());
                    let thread = std::thread::spawn(move || {
                        if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                            wake.recv_timeout(limit)
                        {
                            expired.store(true, Ordering::SeqCst);
                            child_usage::kill_group(pid);
                        }
                    });
                    (done, thread)
                });
                let out = if processes > 0 {
                    Self::ended_with_what_it_left(child, &cap)
                } else {
                    child.wait_with_output()
                };
                if let Some((done, thread)) = watchdog {
                    drop(done);
                    let _ = thread.join();
                }
                let _ = writing.join();
                if let Some(guard) = guard {
                    guard.release();
                }
                out
            })
            .with_context(|| format!("running {}", program.display()))?;
        Ok(project_tests::ProjectTestsRan {
            code: exit_code(&out.status),
            stdout: out.stdout.into(),
            stderr: out.stderr.into(),
            timed_out: expired.load(Ordering::SeqCst),
            capped: if cap.reached() { processes } else { 0 },
        })
    }

    /// Read `child`'s two streams on threads of their own, wait until it has
    /// ended, end what it left in its group and in `cap`, then reap it: its id
    /// stays taken until then, so the group kill reaches only its own (#1919).
    fn ended_with_what_it_left(
        mut child: std::process::Child,
        cap: &child_usage::cap::Cap,
    ) -> std::io::Result<std::process::Output> {
        use std::io::Read;
        fn read_beside(
            pipe: Option<impl Read + Send + 'static>,
        ) -> std::thread::JoinHandle<std::vec::Vec<u8>> {
            std::thread::spawn(move || {
                let mut bytes = std::vec::Vec::new();
                if let Some(mut pipe) = pipe {
                    let _ = pipe.read_to_end(&mut bytes);
                }
                bytes
            })
        }
        let stdout = read_beside(child.stdout.take());
        let stderr = read_beside(child.stderr.take());
        let unreaped = child_usage::cap::wait_unreaped(&child);
        if unreaped.is_ok() {
            child_usage::kill_group(child.id());
        }
        cap.end_all();
        let status = child.wait()?;
        unreaped?;
        Ok(std::process::Output {
            status,
            stdout: stdout.join().unwrap_or_default(),
            stderr: stderr.join().unwrap_or_default(),
        })
    }
}

impl project_tests::ProjectTestsProgramHost for ProgramHost {
    fn manifest(&self, root: &Path) -> HostResult<nikaia_compiler::manifest::ManifestFile> {
        self.held(Manifest::read(&root.join("nikaia.toml")).map(|manifest| manifest.file().clone()))
    }

    fn compiler(
        &self,
        verb: &str,
        setting: &str,
        project: &Path,
        dir: &Path,
        own: &Path,
        stdin: &[u8],
        within: i64,
        processes: i64,
        main: &Path,
        denies: Option<&str>,
    ) -> HostResult<project_tests::ProjectTestsRan> {
        let mut command = std::process::Command::new(&self.exe);
        command
            .args([verb, "--project"])
            .arg(project)
            .env(nikaia_std::fs::TEST_DIR_VAR, own)
            .env(nikaia_std::env::MAIN_VAR, main);
        match denies {
            Some(word) => command.env(project_check::project_check_deny_var(), word),
            None => command.env_remove(project_check::project_check_deny_var()),
        };
        if kani_asked() {
            command.arg("--kani");
            // The build runs `cargo kani` on the program's crate (#3671).
            if verb == "build" {
                command.env("NIKAIA_KANI_VERIFY", "1");
            }
        }
        let (seed, cache) = seed_var();
        command.env(seed, cache);
        if verb == "build" {
            command.env("CARGO_TERM_QUIET", "true");
        } else if let Some(config) = one_thread_config(setting) {
            command.env(nikaia_std::rt::config::PATH_VAR, config);
        }
        self.held(self.ran(&self.exe, command, dir, stdin, within, processes))
    }

    fn explained(
        &self,
        args: &[String],
        entry: &Path,
        own: &Path,
        main: &Path,
    ) -> HostResult<nikaia_std::bytes::Bytes> {
        let mut command = std::process::Command::new(&self.exe);
        command
            .arg("check")
            .args(args)
            .arg(entry)
            .env(nikaia_std::env::MAIN_VAR, main)
            .env_remove(project_check::project_check_deny_var());
        self.held(
            self.ran(&self.exe, command, own, &[], 0, 0)
                .map(|out| out.stdout),
        )
    }

    fn built(
        &self,
        setting: &str,
        project: &Path,
        dir: &Path,
        own: &Path,
        stdin: &[u8],
        within: i64,
        processes: i64,
        main: &Path,
    ) -> HostResult<Option<project_tests::ProjectTestsRan>> {
        let binary = project
            .join("target")
            .join("nikaia")
            .join("bin")
            .join(format!("program_test{}", std::env::consts::EXE_SUFFIX));
        if !binary.is_file() {
            return Ok(None);
        }
        let mut command = std::process::Command::new(&binary);
        command
            .env(nikaia_std::fs::TEST_DIR_VAR, own)
            .envs(test_launch_vars(main, setting))
            .env_remove(project_check::project_check_deny_var());
        self.held(
            self.ran(&binary, command, dir, stdin, within, processes)
                .map(Some),
        )
    }

    fn batched(
        &self,
        _setting: &str,
        project: &Path,
        own: &Path,
        list: &Path,
        within: i64,
        main: &Path,
        keys: bool,
    ) -> HostResult<project_tests::ProjectTestsBatchBuilt> {
        let listing = if keys {
            project_test_runs::project_test_runs_var()
        } else {
            project_batch::project_batch_var()
        };
        let mut command = std::process::Command::new(&self.exe);
        command
            .args(["build", "--project"])
            .arg(project)
            .env(nikaia_std::fs::TEST_DIR_VAR, own)
            .env(listing, list)
            .env(nikaia_std::env::MAIN_VAR, main)
            .env("CARGO_TERM_QUIET", "true");
        let built = self.held(self.ran(&self.exe, command, own, &[], within, 0))?;
        let binary = project
            .join("target")
            .join("nikaia")
            .join("bin")
            .join(format!("program_test{}", std::env::consts::EXE_SUFFIX));
        Ok(project_tests::ProjectTestsBatchBuilt {
            binary: (built.code == 0 && !built.timed_out && binary.is_file()).then_some(binary),
            timed_out: built.timed_out,
        })
    }

    fn ran_batched(
        &self,
        setting: &str,
        binary: &Path,
        name: &str,
        dir: &Path,
        own: &Path,
        stdin: &[u8],
        within: i64,
        processes: i64,
        main: &Path,
    ) -> HostResult<project_tests::ProjectTestsRan> {
        let mut command = std::process::Command::new(binary);
        command
            .arg(name)
            .env(nikaia_std::fs::TEST_DIR_VAR, own)
            .envs(test_launch_vars(main, setting))
            .env_remove(project_check::project_check_deny_var());
        self.held(self.ran(binary, command, dir, stdin, within, processes))
    }
}

/// Run it, with the program's own arguments and every stream its own.
///
/// Nothing is captured and nothing is translated: what a running program writes
/// is the program's, and the last thing a compiler should do is stand between
/// the two.
///
/// **On Unix this process becomes the program** (#281). Started as a child, it
/// outlived a `nikaia run` that was killed - by a supervisor, by `timeout`, by
/// this repository's own tests - and kept its port. Replaced, it has this
/// process's id, its signals and its exit status, and there is nothing left
/// behind to orphan. What this compiler wrote is flushed first, since nothing
/// of this process runs afterwards to do it.
/// What `project_drive_drive_to` (`tools/project_drive.nika`) asks of the
/// compiler: the project, the build's arguments, and the Rust values made on
/// the way - the members with their manifests and what each lowering keeps
/// for its ledgers. The error of a step that failed is
/// kept here and handed back unchanged.
struct DriveHost<'a> {
    project: &'a Project,
    program_args: &'a [String],
    want: Explain,
    allowlist: Option<&'a Path>,
    members: RefCell<Vec<Member>>,
    /// Each lowered member's ledger, derived file and proofs, by index.
    kept: RefCell<BTreeMap<i64, Lowered>>,
    failed: RefCell<Option<anyhow::Error>>,
}

impl DriveHost<'_> {
    /// `result` for the Nikaia side, its error kept to be handed back.
    fn held<T>(&self, result: Result<T>) -> HostResult<T> {
        result.map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }

    /// What the build threw, as the error it was before the move: a refusal
    /// stays a refusal, a failure a plain error, a host step's error itself.
    fn error(&self, error: Box<dyn std::error::Error>) -> anyhow::Error {
        let thrown = error
            .downcast_ref::<nikaia_std::error::Raised>()
            .and_then(|raised| raised.inner().downcast_ref::<ProjectDriveRefusal>());
        match thrown {
            Some(ProjectDriveRefusal::Refused(why)) => refused!("{why}"),
            Some(ProjectDriveRefusal::Failed(why)) => anyhow!("{why}"),
            Some(ProjectDriveRefusal::Host) | None => self
                .failed
                .borrow_mut()
                .take()
                .unwrap_or_else(|| anyhow!("{error}")),
        }
    }
}

impl project_drive::ProjectDriveHost for DriveHost<'_> {
    fn entry(&self) -> PathBuf {
        self.project.entry()
    }

    fn explain_if_asked(&self) -> HostResult<()> {
        // The package is read a second time here rather than threaded out of
        // `lower`: reading it is parsing, and paying for it only when somebody
        // asked is cheaper than reshaping the build for a flag nobody usually
        // passes.
        if !self.want.asked() {
            return Ok(());
        }
        let project = self.project;
        self.held((|| {
            let program =
                modules::Program::read_with(&project.entry(), &project.packages_quiet()?)?;
            let reads = reads_for(&Layout::resolve(&project.entry()), self.allowlist)?;
            explain(&program, &project.settings, self.want, &reads)
        })())
    }

    fn drive_members(&self) -> HostResult<Vec<ProjectMembersMember>> {
        let members = self.held(self.project.members())?;
        let parts = members
            .iter()
            .map(|m| ProjectMembersMember {
                name: m.name.clone(),
                root: m.root.clone(),
                entry: m.entry.clone(),
                dependencies: m.dependencies.clone(),
                fetched: m.fetched.clone(),
            })
            .collect();
        *self.members.borrow_mut() = members;
        Ok(parts)
    }

    fn lower_member(
        &self,
        at: i64,
        no_cache: bool,
        writes: bool,
        crate_root: &str,
    ) -> HostResult<project_drive::ProjectDriveLowered> {
        let project = self.project;
        let members = self.members.borrow();
        let member = &members[at as usize];
        // **Below a hand-written root** (ADR-rust-boundary-1 D23, #1447) the member's
        // items are `crate::<native>`, and the lowering is asked for that.
        let rooted;
        let mut settings = if crate_root == project.settings.build.crate_root {
            &project.settings
        } else {
            rooted = project.settings.rooted_at(crate_root);
            &rooted
        };
        // **Only the entry writes the allocator** (ADR-327 D9): a program
        // test links its package, and a binary takes one.
        let dependency;
        if at != 0 {
            let mut changed = settings.clone();
            changed.build.counts_heap = false;
            // **A dependency is built at `allow`** (Part III,
            // `unproved-checks`): the level is the package built's.
            changed.words =
                project_settings::project_settings_of_a_dependency(&changed.words, &member.name);
            // **A package's own test program reaches its private names**
            // ([ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md) D17): the
            // package is lowered for it with every item `pub`, under a key of
            // its own, and linked by that program alone.
            changed.build.every_item_public =
                project_tests::project_tests_tests_of(&member.root, &project.entry())
                    || modules::offers_typed_rules(&member.root);
            dependency = changed;
            settings = &dependency;
        }
        let outer = WARNED.with(|warned| warned.replace(project.warned));
        // The canonical path, not the spelling (#2449): what the abort
        // table bakes in; `launch_vars` hands the spelling to the program.
        let shown = match &project.written {
            Some(written) if canonical(&member.entry) == canonical(&project.entry()) => {
                Some(canonical(written).display().to_text())
            }
            _ => None,
        };
        let shown_outer = SHOWN_AS.with(|cell| cell.replace(shown));
        let written_outer = PROOFS_WRITTEN.with(|written| written.replace(writes));
        let dependency_outer = AS_DEPENDENCY.with(|d| d.replace(at != 0));
        let lowered = lower_reading(
            &member.entry,
            settings,
            no_cache,
            &member.dependencies,
            self.allowlist,
        );
        PROOFS_WRITTEN.with(|written| written.set(written_outer));
        AS_DEPENDENCY.with(|d| d.set(dependency_outer));
        SHOWN_AS.with(|cell| cell.replace(shown_outer));
        WARNED.with(|warned| warned.set(outer));
        let mut lowered = self.held(lowered)?;
        let out = project_drive::ProjectDriveLowered {
            rust: std::mem::take(&mut lowered.rust),
            sources: std::mem::take(&mut lowered.sources),
            notes: std::mem::take(&mut lowered.notes),
            moved: std::mem::take(&mut lowered.moved),
            header: lowered.header.take(),
            python: lowered.python.take(),
            node: lowered.node.take(),
            java: lowered.java.take(),
            js: lowered.js.take(),
            dts: lowered.dts.take(),
        };
        self.kept.borrow_mut().insert(at, lowered);
        Ok(out)
    }

    /// **The libraries the `extern` blocks of `own` name**, each with the
    /// first file naming it (ADR-324 D2): a read of the parsed tree, which
    /// stays with the parser (#557); the checks are `libraries.nika`'s.
    fn extern_libraries(&self, own: &[PathBuf]) -> BTreeMap<String, PathBuf> {
        let mut out = BTreeMap::new();
        for source in own {
            let Ok(text) = std::fs::read_to_string(source) else {
                continue;
            };
            // **A file that does not parse names nothing here**: the lowering
            // of the same file is what says why, in its own words.
            let Ok(parsed) = crate::parser::parse_to_ast(&text) else {
                continue;
            };
            for item in &parsed.program.items {
                if let crate::ast::Item::Extern {
                    library: Some(name),
                    ..
                } = &item.node
                {
                    out.entry(name.clone()).or_insert_with(|| source.clone());
                }
            }
        }
        out
    }

    fn library_entries(&self, at: i64) -> BTreeMap<String, String> {
        self.members.borrow()[at as usize]
            .manifest
            .libraries()
            .clone()
    }

    fn write_ledgers(&self, at: i64, locked: bool) -> HostResult<()> {
        let members = self.members.borrow();
        let root = &members[at as usize].root;
        let mut kept = self.kept.borrow_mut();
        let lowered = kept.get_mut(&at).expect("the member is lowered first");
        self.held((|| {
            // **The proofs first** (ADR-270 D19 as amended on #2977, D22): a
            // `--locked` build searches nothing, so a contract that moved
            // where the file lacks an entry is only that.
            write_proofs(root, lowered.proofs.as_ref(), locked, at != 0)?;
            write_ledger(&root.join("nikaia.contracts"), &lowered.ledger, locked)?;
            write_ledger(&root.join("nikaia.derived"), &lowered.derived, locked)?;
            if let Some((lock, unit)) = lowered.stale_unit.take() {
                refuse_stale_unit(&lock, &unit)?;
            }
            // **Now the entry its key names exists** (#2446).
            if let (Some(pending), Some(book)) = (lowered.pending.take(), lowered.proofs.as_ref()) {
                pending.record(book, at != 0);
            }
            Ok(())
        })())
    }

    fn tests_build(&self) -> bool {
        self.project.settings.words.tests && self.project.variant.is_some()
    }

    fn eprint(&self, text: &str) {
        say(text);
    }

    fn write_if_changed(&self, path: &Path, text: &str) -> HostResult<()> {
        self.held(write_if_changed(path, text).map(|_| ()))
    }

    fn write_publishable(&self) -> HostResult<()> {
        let written = nikaia_std::rt::exec::block_on(project_drive::project_drive_publishable(
            &self.project.root,
            self.project.manifest.file(),
        ));
        self.held(written.map_err(|thrown| anyhow!("{thrown}")))
    }

    fn hand_modules(&self, at: i64) -> String {
        let members = self.members.borrow();
        let member = &members[at as usize];
        nikaia_std::rt::exec::block_on(project_drive::project_drive_hand_modules(
            &member.root,
            member.manifest.file(),
        ))
    }

    fn write_spliced(&self, src: &Path, lowered: &str) -> HostResult<()> {
        let written = nikaia_std::rt::exec::block_on(project_drive::project_drive_spliced(
            &self.project.root,
            self.project.manifest.file(),
            src,
            lowered,
        ));
        self.held(written.map_err(|thrown| anyhow!("{thrown}")))
    }

    fn gen_dir(&self) -> PathBuf {
        self.project.gen_dir()
    }

    fn switches_path(&self) -> PathBuf {
        self.project.switches_path()
    }

    fn own_dir(&self) -> PathBuf {
        self.project.own_dir()
    }

    fn choices(&self) -> (String, String) {
        let choices = self.project.settings.choices();
        (choices.build.to_text(), choices.backend.to_text())
    }

    fn compiler(&self) -> String {
        crate::compiler_identity().to_text()
    }

    fn toolchain_is_new_enough(&self) -> Option<String> {
        // The held answer (#2421): a run whose program is built asks no
        // `rustc` for its version.
        toolchain_is_new_enough_as(
            crate::comptime_run::rustc_version(),
            crate::emit::RUST_FLOOR,
        )
        .err()
        .map(|error| format!("{error:#}"))
    }

    fn rustc_version(&self) -> String {
        crate::comptime_run::rustc_version().to_text()
    }

    // ADR-platform-layer-v1 D2, D7 item 3: the outer build's roots, handed
    // through (ADR-raw-sinks-1 D17 item 7).
    fn project_root(&self) -> PathBuf {
        self.project.root.clone()
    }

    fn std_sources(&self) -> PathBuf {
        Sysroot::resolve().root().to_path_buf()
    }

    fn target_triple(&self) -> String {
        self.project.settings.build.target.triple().to_text()
    }

    fn host_triple(&self) -> Option<String> {
        crate::emit::host_target().map(|target| target.triple().to_text())
    }

    fn toolchain_can_build_for(&self, triple: &str) -> bool {
        toolchain_can_build_for(triple)
    }

    fn write_workspace(&self, rust: &[String], std_tree: &str) -> HostResult<PathBuf> {
        let project = self.project;
        let members = self.members.borrow();
        self.held(
            project
                .cargo_workspace(&members, rust)
                .and_then(|mut workspace| {
                    workspace.std_tree = std_tree.to_string();
                    workspace.write_to(&project.build_dir())
                }),
        )
    }

    fn member_manifest(&self, at: i64, rust: &str) -> HostResult<String> {
        let members = self.members.borrow();
        self.held(
            self.project
                .cargo_member(&members[at as usize], rust, CrateKind::Lib)
                .map(|member| String::from(member.render())),
        )
    }

    fn features(&self) -> Vec<nikaia_compiler::manifest::ManifestFeature> {
        self.project.manifest.file().features.clone()
    }

    fn rust_library(&self) -> Option<nikaia_compiler::manifest::ManifestRustLibrary> {
        self.project.manifest.file().rust_library.clone()
    }

    fn manifest_text(&self) -> (String, String) {
        let path = self.project.root.join("nikaia.toml");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        (path.display().to_text(), String::from(text))
    }

    fn runs_without_cargo(&self, link_flags: &[String]) -> bool {
        self.project
            .runs_without_cargo(&self.members.borrow(), link_flags)
    }

    fn compile_fast(&self, rust: &str) -> HostResult<Option<project_drive::ProjectDriveFast>> {
        let project = self.project;
        let crate_name = self.members.borrow()[0].name.replace('-', "_");
        let built = self.held(crate::run_fast::compile(
            &project.own_dir().join("fast"),
            &crate_name,
            rust,
            &project
                .gen_dir()
                .join(&crate_name)
                .join(format!("{crate_name}.rs")),
        ))?;
        Ok(built.map(|built| project_drive::ProjectDriveFast {
            messages: built.messages,
            binary: built.binary,
        }))
    }

    fn settings_env(&self) -> Vec<(String, String)> {
        let mut env: Vec<(String, String)> = self
            .project
            .settings
            .as_env()
            .into_iter()
            .map(|(name, value)| (name, value.to_string_lossy().to_text()))
            .collect();
        // **The package whose own test program this is** (ADR-testing-v1 D14, D17):
        // the wrapper lowers it with every item `pub`, as `lower_member` does,
        // and lets the program reach its private names.
        let entry = self.project.entry();
        let tested: Vec<String> = self
            .members
            .borrow()
            .iter()
            .skip(1)
            .filter(|member| project_tests::project_tests_tests_of(&member.root, &entry))
            .map(|member| canonical(&member.root).display().to_text())
            .collect();
        if !tested.is_empty() {
            env.push((
                project_tests::project_tests_tested_var(),
                tested.join("\u{1f}").to_text(),
            ));
        }
        // **The packages the entry depends on** (Part III, `unproved-checks`):
        // the wrapper lowers them at `allow`, as `lower_member` does.
        let dependencies: Vec<String> = self
            .members
            .borrow()
            .iter()
            .skip(1)
            .map(|member| canonical(&member.root).display().to_text())
            .collect();
        if !dependencies.is_empty() {
            env.push((
                DEPENDENCIES_VAR.to_text(),
                dependencies.join("\u{1f}").to_text(),
            ));
        }
        env
    }

    fn root_tag(&self) -> String {
        self.project.root_tag()
    }

    fn shown_as(&self) -> Option<(String, String)> {
        self.project.written.as_ref().map(|written| {
            (
                canonical(&self.project.entry()).display().to_text(),
                written.display().to_text(),
            )
        })
    }

    fn entry_without_main(&self) -> Option<String> {
        let source = std::fs::read_to_string(self.project.entry()).ok()?;
        let parsed = crate::parser::parse_unrefined(&source).ok()?;
        let has_main = parsed.program.items.iter().any(|item| {
            matches!(&item.node, crate::ast::Item::Fn { name: Some(name), .. }
                if parsed.text(*name) == "main")
        });
        (!has_main).then(|| String::from(source))
    }

    fn allowlist(&self) -> HostResult<Option<PathBuf>> {
        let Some(list) = self.allowlist else {
            return Ok(None);
        };
        self.held(
            list.canonicalize()
                .with_context(|| format!("reading the allowlist `{}`", list.display()))
                .map(Some),
        )
    }

    fn cpu_rustflags(&self) -> HostResult<Option<String>> {
        self.held(self.project.settings.cpu_rustflags())
    }

    // ADR-platform-layer-v1 D2, D5 (#2608): what the outer build reads of
    // the platform and the settings, handed through; the choices around it
    // are `project_drive.nika`'s.
    fn rlib_cache(&self) -> HostResult<PathBuf> {
        let project = self.project;
        let cpu = self.held(project.settings.cpu_key())?;
        Ok(Sysroot::resolve().rlib_cache(
            &project.settings.words.target,
            &project.codegen(),
            &project.settings.std_features(),
            &cpu,
        ))
    }

    fn where_tools_start(&self) -> PathBuf {
        Layout::where_tools_start()
    }

    fn own_exe(&self) -> HostResult<PathBuf> {
        self.held(std::env::current_exe().context("finding this compiler's own path"))
    }

    fn cargo_config(&self) -> Vec<String> {
        self.project.settings.cpu_config()
    }

    fn program_args(&self) -> Vec<String> {
        self.program_args.iter().cloned().collect()
    }

    fn launch_vars(&self) -> Vec<(String, String)> {
        self.program_vars()
            .into_iter()
            .map(|(name, value)| (name.to_text(), value.to_string_lossy().to_text()))
            .collect()
    }

    fn is_library(&self) -> bool {
        self.project.settings.library()
    }

    fn settle(&self) {
        crate::cache_settle();
    }

    fn report(&self, messages: &str) -> HostResult<()> {
        // The entry is the first member (`members_of`).
        let (checks, map) = self
            .kept
            .borrow()
            .get(&0)
            .map(|lowered| (lowered.raw_path_checks.clone(), lowered.map.clone()))
            .unwrap_or_default();
        let members = self.members.borrow();
        let entry = members.first().map(|member| member.name.as_str());
        self.held(
            self.project
                .report(messages, entry, self.allowlist, checks, map),
        )
    }

    fn package_name(&self) -> Option<String> {
        self.project.manifest.package_name().map(str::to_text)
    }

    fn bind(&self) -> Option<String> {
        self.project.settings.words.bind.clone()
    }

    fn bind_features(&self) -> Option<Vec<String>> {
        self.project.settings.words.bind_features.clone()
    }

    fn own_copy(&self, built: &Path) -> HostResult<PathBuf> {
        self.held(self.project.own_copy(built))
    }

    // Platform calls (ADR-platform-layer-v1): `nikaia.lock` is the
    // `Lockfile`'s file, so its record of the crates is read and written
    // through it; `project_pins` decides what goes in.
    fn lock_pins(&self) -> HostResult<Option<String>> {
        let path = self.project.lock_path();
        if !path.is_file() {
            return Ok(None);
        }
        self.held(
            Lockfile::load(&path, env!("NIKAIA_RUSTC_VERSION"))
                .map(|lock| Some(lock.pins.to_text())),
        )
    }

    fn write_lock_pins(&self, pins: &str) -> Option<String> {
        let path = self.project.lock_path();
        Lockfile::load(&path, env!("NIKAIA_RUSTC_VERSION"))
            .and_then(|mut lock| {
                lock.pins = pins.to_string();
                lock.save(&path)
            })
            .err()
            .map(|error| format!("{error:#}"))
    }

    fn run_directly(&self, binary: &Path) -> HostResult<i32> {
        // **The record of this run** (#2421), for a program `rustc` built
        // into its slot here: the next run of the same file starts it at once.
        if let Some(ran) = ran().take()
            && let Some(inputs) = ran.inputs
            && binary.starts_with(self.project.own_dir().join("fast").join("slots"))
        {
            block_on(project_drive::project_drive_ran_write(
                &ran.record,
                &ran.key,
                binary,
                &inputs,
                &ran.said,
            ));
        }
        self.held(run_directly(
            binary,
            self.program_args,
            &self.program_vars(),
        ))
    }
}

impl DriveHost<'_> {
    /// **What `nikaia run` hands the program it starts**
    /// ([ADR-program-path-1](../../../docs/specification/adr/adr-program-path-1.md)
    /// D3): this `nikaia` as `env::current_exe`, and as `env::current_main`
    /// the file the program stands in as - one its own launcher handed this
    /// run (`nikaia test`'s test file), else the `.nika` file `run` was
    /// given, else the project's entry point.
    fn program_vars(&self) -> std::vec::Vec<(std::string::String, std::ffi::OsString)> {
        let main = self
            .project
            .written
            .clone()
            .unwrap_or_else(|| self.project.entry());
        launch_vars(Some(&main))
    }
}

/// [`DriveHost`]'s `program_vars`, with `main` the file the program stands in
/// for where no launcher named one: also a run that finds its program built
/// (#2421).
fn launch_vars(main: Option<&Path>) -> std::vec::Vec<(std::string::String, std::ffi::OsString)> {
    let given = main;
    let mut vars = std::vec::Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        vars.push((
            std::string::String::from(nikaia_std::env::EXE_VAR),
            exe.into_os_string(),
        ));
    }
    let main = std::env::var_os(nikaia_std::env::MAIN_VAR)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            main.map(|main| {
                std::path::absolute(main)
                    .unwrap_or_else(|_| main.to_path_buf())
                    .into_os_string()
            })
        })
        .unwrap_or_default();
    let (name, file) = runtime_file_var(Path::new(&main));
    vars.push((std::string::String::from(name), file));
    vars.push((std::string::String::from(nikaia_std::env::MAIN_VAR), main));
    // **The spelling the run was given** (#2449): the program was built under
    // the file's canonical path, and its stops name the file as it was given.
    if let Some(given) = given {
        let shown = nikaia_std::runtime::shown_value(
            &canonical(given).display().to_text(),
            &given.display().to_text(),
        );
        vars.push((
            std::string::String::from(nikaia_std::env::SHOWN_VAR),
            std::ffi::OsString::from(shown.as_str()),
        ));
    }
    vars
}

#[cfg(unix)]
fn run_directly(
    binary: &std::path::Path,
    args: &[String],
    vars: &[(std::string::String, std::ffi::OsString)],
) -> Result<i32> {
    use std::io::Write;
    use std::os::unix::process::CommandExt;
    std::io::stdout().flush().ok();
    std::io::stderr().flush().ok();
    // `exec` returns only when it failed to replace this process.
    let error = std::process::Command::new(binary)
        .args(args)
        .envs(vars.iter().map(|(name, value)| (name, value)))
        .exec();
    Err(error).with_context(|| format!("running {}", binary.display()))
}

#[cfg(not(unix))]
fn run_directly(
    binary: &std::path::Path,
    args: &[String],
    vars: &[(std::string::String, std::ffi::OsString)],
) -> Result<i32> {
    let status = std::process::Command::new(binary)
        .args(args)
        .envs(vars.iter().map(|(name, value)| (name, value)))
        .status()
        .with_context(|| format!("running {}", binary.display()))?;
    // A program killed by a signal has no exit code. `1` is what a shell would
    // report for one, and the alternative - claiming success - is the one answer
    // that must not be given.
    Ok(status.code().unwrap_or(1))
}

/// **Where the compiler's own sub-builds compile `std`** (#1705), and the
/// triple they pass Cargo as `--target`: the two bundles
/// (`tools/comptime_bundle.nika`) and every grammar run's parser.
///
/// **The tree a program with no settings is built in** (`Sysroot::rlib_cache`,
/// ADR-002 D4), with the program's `--target` and the profile a generated
/// workspace gives its dependencies, so Cargo compiles `std` there once for the
/// sub-builds and the program alike. They run in the driver, before the
/// program's Cargo build takes that tree's lock. **Inside that build** - the
/// compiler as its `rustc`, under [`WRAPPER_MARKER`] - the lock is held, and a
/// sub-build there would wait on it for ever; one asked there (a record the
/// driver wrote finds a bundle without one, `comptime_bundle_recorded`) goes
/// to `build-time/<key>` beside it. A program with settings of its own has a
/// tree of its own and shares nothing with them. Asked once a process.
pub fn build_time_tree() -> (PathBuf, String) {
    static HELD: std::sync::OnceLock<(PathBuf, String)> = std::sync::OnceLock::new();
    let (tree, triple) = HELD.get_or_init(|| {
        let manifest = Manifest::default();
        let inside = std::env::var_os(WRAPPER_MARKER).is_some();
        // Settings with nothing set do not fail; were they to, the
        // sub-builds still get a tree of their own, for this machine. The
        // program's `[trust]` is kept: these settings are no program's
        // (ADR-trust-v1 D3).
        let trust = crate::build_state::program_trust_table();
        let races = crate::build_state::program_races_table();
        let target = crate::build_state::build_target_name();
        let resolved = Settings::resolve(&manifest, None);
        crate::build_state::program_trust(&trust);
        crate::build_state::program_races(&races);
        crate::build_state::build_target(&target);
        match resolved {
            Ok(settings) => {
                let codegen = Codegen::new(
                    &manifest.codegen_for(&settings.words.target, false),
                    &settings.panic_strategy(),
                );
                let program = Sysroot::resolve().rlib_cache(
                    &settings.words.target,
                    &codegen,
                    &settings.std_features(),
                    "",
                );
                let tree = match (inside, program.file_name()) {
                    (true, Some(key)) => Layout::user_cache_dir().join("build-time").join(key),
                    _ => program,
                };
                (tree, settings.build.target.triple().to_text())
            }
            Err(_) => (
                Layout::user_cache_dir()
                    .join("build-time")
                    .join("unsettled"),
                crate::emit::default_target().triple().to_text(),
            ),
        }
    });
    // Marked used at every ask, as `rlib_cache` does for a program, so
    // `prune` keeps it while it is used and evicts it after.
    orchestrator::cache::use_entry(tree);
    (tree.clone(), triple.clone())
}

/// The same, for a program this compiler wrote for its own use — the parser a
/// grammar run compiles ([`crate::grammar_run`]).
///
/// **The same table a program gets**, rendered: a parser compiled against a
/// different `winnow` from the one the program links is a type error at every
/// `Stream`, and the point of compiling the generated parser at all is that it
/// *is* the program's parser.
pub fn runtime_dependencies_for(rust: &str) -> Vec<(String, String)> {
    runtime_dependencies(rust, &crate::emit::Build::default())
        .map(|table| {
            table
                .into_iter()
                .map(|(name, value)| (format!("{name:?}"), value.to_text()))
                .collect()
        })
        .unwrap_or_default()
}

/// The runtime crates `rust` names (`project_settings_runtime_crates`), each
/// with its declaration: `std` by path into the sysroot, the other two as
/// `build.rs` baked them in.
fn runtime_dependencies(
    rust: &str,
    build: &crate::emit::Build,
) -> Result<BTreeMap<std::string::String, toml::Value>> {
    let mut out = BTreeMap::new();
    let named = project_settings::project_settings_runtime_crates(rust);

    if named.iter().any(|name| name == "nikaia-std") {
        let mut table = toml::Table::new();
        table.insert(
            "path".to_string(),
            toml::Value::String(Sysroot::resolve().std_dir().to_string_lossy().to_string()),
        );
        // **A declined guarantee reaches the crate that carries it**
        // ([ADR-281](../../docs/specification/adr/adr-281.md) D36). The check
        // lives in `std`, so the switch is a Cargo feature: on by default, and
        // a program that declined it builds `std` without it. The compiled-`std`
        // cache keys on the word too (`Sysroot::rlib_cache`), or the second
        // project on this machine would link the first one's answer.
        // The rest of the default stays on: a program's `std` is whole, sockets
        // and the file ring with it (`async-io`, #2152).
        let mut features = std::vec::Vec::new();
        // **WebAssembly has no sockets and no file ring** (ADR-284 D36): its
        // `std` is built without `async-io`, the reentrancy check as chosen.
        if build.target.is_webassembly() {
            table.insert("default-features".to_string(), toml::Value::Boolean(false));
            if build.reentrancy_check.is_on() {
                features.push(toml::Value::String("reentrancy-check".to_string()));
            }
        } else if !build.reentrancy_check.is_on() {
            table.insert("default-features".to_string(), toml::Value::Boolean(false));
            features.push(toml::Value::String("async-io".to_string()));
        }
        // **The task records live in `std`** (ADR-tasks-view-v1 D2): a
        // feature of its own, off unless `[build] task-view = "yes"`.
        if build.task_view.is_on() {
            features.push(toml::Value::String("task-view".to_string()));
        }
        if !features.is_empty() {
            table.insert("features".to_string(), toml::Value::Array(features));
        }
        out.insert("nikaia-std".to_string(), toml::Value::Table(table));
    }

    for (crate_name, declaration) in [
        ("winnow-grammar", env!("NIKAIA_RUNTIME_WINNOW_GRAMMAR")),
        ("winnow", env!("NIKAIA_RUNTIME_WINNOW")),
    ] {
        if !named.iter().any(|name| name == crate_name) {
            continue;
        }
        let value: toml::Value = toml::from_str(&format!("value = {declaration}"))
            .map(|table: toml::Table| table["value"].clone())
            .with_context(|| {
                format!("the `{crate_name}` declaration this compiler was built with")
            })?;
        out.insert(crate_name.to_string(), value);
    }

    Ok(out)
}

/// The wrapper: what Cargo runs in `rustc`'s place, for workspace members.
///
/// Cargo calls this as `nikaia <rustc> <args…>`; what it decides and does is
/// `project_drive_wrapper` (`tools/project_drive.nika`). The invocation, the
/// lowering and the dependency file stay here, behind [`WrapperHost`].
pub fn wrapper_main() -> Result<i32> {
    let argv: Vec<OsString> = std::env::args_os().skip(1).collect();
    let invocation = Invocation::parse(&argv, EXTENSION)
        .ok_or_else(|| anyhow!("{WRAPPER_MARKER} is set but no `rustc` was named"))?;
    let host = WrapperHost {
        invocation: RefCell::new(invocation),
        failed: RefCell::new(None),
    };
    block_on(project_drive::project_drive_wrapper(&host))
        .map_err(|error| host.failed.take().unwrap_or_else(|| anyhow!("{error}")))
}

/// What `project_drive_wrapper` asks of the compiler: the `rustc` invocation
/// Cargo made, the lowering and the dependency file; a refusal is kept in
/// `failed`.
struct WrapperHost {
    invocation: RefCell<Invocation>,
    failed: RefCell<Option<anyhow::Error>>,
}

impl WrapperHost {
    /// `result` for the Nikaia side, its error kept to be handed back.
    fn held<T>(&self, result: Result<T>) -> HostResult<T> {
        result.map_err(|error| {
            let said = format!("{error:#}");
            *self.failed.borrow_mut() = Some(error);
            said.into()
        })
    }
}

/// **Lowers `source` as the project build does**, for the wrapper
/// (`ProjectDriveWrapperHost::lower`): under the settings the environment
/// carries and the packages its manifest names; a `program` counts the heap
/// (ADR-327 D9), and `root` lowers it as that module of another crate
/// (`Build::crate_root`, #1582), whose allocator the crate declares.
fn wrapper_lower(
    source: &Path,
    no_cache: bool,
    allowlist: Option<&Path>,
    shown: Option<&str>,
    program: bool,
    root: Option<&str>,
) -> Result<Lowered> {
    let mut settings = Settings::from_env()?;
    if let Some(root) = root {
        settings = settings.rooted_at(root);
    }
    settings.build.counts_heap = program && root.is_none();
    let manifest = Manifest::find(source)?;
    let mut dependency = false;
    // **A dependency is built at `allow`** (Part III, `unproved-checks`):
    // the drive names the entry's dependencies in `DEPENDENCIES_VAR`.
    if let (Some(root), Some(dependencies)) = (manifest.root(), std::env::var_os(DEPENDENCIES_VAR))
    {
        let named = canonical(root).display().to_text();
        if dependencies
            .to_string_lossy()
            .split('\u{1f}')
            .any(|each| each == named.as_str())
        {
            dependency = !program;
            // **Every item `pub`** where the program built is one of the
            // package's own tests (ADR-testing-v1 D17) or holds a copy of its code,
            // as `lower_member` decides it.
            settings.build.every_item_public = !program
                && (project_tests::project_tests_tests_of(root, source)
                    || modules::offers_typed_rules(root));
            settings.words = project_settings::project_settings_of_a_dependency(
                &settings.words,
                manifest.package_name().unwrap_or(""),
            );
        }
    }
    // **The packages, found the same way the project build finds
    // them**: the manifest above the `.nika` path Cargo handed over,
    // read here because a dependency list is not a switch the
    // environment could carry. `packages_of` is the one resolution
    // rule, so the two cannot disagree about what the program is.
    let packages = match manifest.root() {
        Some(root) => packages_of(&manifest, root, false, settings.words.tests)?,
        None => Vec::new(),
    };
    let shown_outer = SHOWN_AS.with(|cell| cell.replace(shown.map(String::from)));
    let mut lowered = lower_reading(source, &settings, no_cache, &packages, allowlist);
    SHOWN_AS.with(|cell| cell.replace(shown_outer));
    // **A test block reaches the package's own Rust** (ADR-rust-boundary-1
    // D24), and a package below the program calls its own too: the same
    // splice the drive writes before Cargo starts
    // (`project_drive_hand_modules`), so the two write the same bytes.
    if (dependency || (program && root.is_none() && settings.words.tests))
        && let (Ok(done), Some(at)) = (lowered.as_mut(), manifest.root())
    {
        done.rust.push_str(&nikaia_std::rt::exec::block_on(
            project_drive::project_drive_hand_modules(at, manifest.file()),
        ));
    }
    lowered
}

/// **Set in a wrapper that lowers a batch of test programs** (#1582): its
/// programs share their dependencies, so a dependency's file is checked once
/// for all of them (`project_lower_check`), not once per program.
static BATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether this lowering is one program of such a batch: not under `nikaia
/// lsp`, which keeps every unit's facts.
pub(crate) fn in_a_batch() -> bool {
    BATCH.load(std::sync::atomic::Ordering::Relaxed) && !diagnostics::is_collecting()
}

/// The batch's shared memo of what a dependency's file said
/// (`project_lower_check`, which builds the key and replays it).
static BATCH_CHECKED: std::sync::Mutex<BTreeMap<String, project_lower::UnitSaid>> =
    std::sync::Mutex::new(BTreeMap::new());

impl project_drive::ProjectDriveWrapperHost for WrapperHost {
    fn source_path(&self) -> Option<PathBuf> {
        self.invocation.borrow().source_path()
    }

    /// Record one invocation, if anybody asked: `project_settings_trace`.
    fn trace(&self, verdict: &str) {
        let invocation = self.invocation.borrow();
        block_on(project_settings::project_settings_trace(
            TRACE_VAR,
            invocation.crate_name.as_deref(),
            invocation.is_a_probe(),
            verdict,
            &SettingsHost,
        ));
    }

    fn run(&self) -> HostResult<i32> {
        self.held(self.invocation.borrow().run())
    }

    fn crate_name(&self) -> Option<String> {
        self.invocation
            .borrow()
            .crate_name
            .clone()
            .map(String::from)
    }

    fn lower(
        &self,
        source: &Path,
        no_cache: bool,
        allowlist: Option<&Path>,
        shown: Option<&str>,
        program: bool,
    ) -> HostResult<(String, Vec<PathBuf>)> {
        let lowered = self.held(wrapper_lower(
            source, no_cache, allowlist, shown, program, None,
        ))?;
        Ok((lowered.rust, lowered.sources))
    }

    /// **A batch's programs lowered on every core** (#1582): each as the
    /// module `roots[k]` names, its dependencies' files checked once for the
    /// whole batch (`project_lower_check`). A program that does not lower is
    /// nothing; the batch leaves it out, and it is built alone.
    fn lower_batch(
        &self,
        sources: &[PathBuf],
        roots: &[String],
        no_cache: bool,
    ) -> Vec<Option<(String, Vec<PathBuf>, String)>> {
        BATCH.store(true, std::sync::atomic::Ordering::Relaxed);
        let order: Vec<usize> = (0..sources.len()).collect();
        crate::sysroot::in_parallel(&order, None, |k| {
            let lowered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                wrapper_lower(&sources[k], no_cache, None, None, true, Some(&roots[k]))
            }));
            match lowered {
                Ok(Ok(lowered)) => Some((lowered.rust, lowered.sources, lowered.warnings)),
                _ => None,
            }
        })
    }

    fn write_if_changed(&self, path: &Path, text: &str) -> HostResult<()> {
        self.held(write_if_changed(path, text).map(|_| ()))
    }

    fn replace_source(&self, generated: &Path) {
        self.invocation.borrow_mut().replace_source(generated);
    }

    fn args(&self) -> Vec<String> {
        let invocation = self.invocation.borrow();
        invocation
            .args
            .iter()
            .map(|arg| arg.to_string_lossy().to_text())
            .collect()
    }

    fn push_arg(&self, arg: &str) {
        self.invocation.borrow_mut().args.push(OsString::from(arg));
    }

    fn rustc(&self) -> String {
        self.invocation.borrow().rustc.to_string_lossy().to_text()
    }

    fn user_cache_dir(&self) -> PathBuf {
        Layout::user_cache_dir()
    }

    fn use_entry(&self, entry: &Path) {
        orchestrator::cache::use_entry(entry);
    }

    /// **`rustc` run as [`Invocation::run`] runs it**, its standard error
    /// passed on line by line as it comes and kept in `said` too, for the
    /// second store to say again on a hit (ADR-021 D14). A `said` that
    /// cannot be written is left out: the store then records nothing.
    fn run_saying(&self, said: &Path) -> HostResult<i32> {
        use std::io::{BufRead, Write};
        let invocation = self.invocation.borrow();
        let mut child = match std::process::Command::new(&invocation.rustc)
            .args(&invocation.args)
            .stderr(std::process::Stdio::piped())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                return self.held(Err(anyhow::Error::new(error)
                    .context(format!("running {}", invocation.rustc.to_string_lossy()))));
            }
        };
        let mut kept: std::vec::Vec<u8> = std::vec::Vec::new();
        if let Some(stderr) = child.stderr.take() {
            let mut reader = std::io::BufReader::new(stderr);
            let mut line: std::vec::Vec<u8> = std::vec::Vec::new();
            while reader
                .read_until(b'\n', &mut line)
                .is_ok_and(|read| read > 0)
            {
                let _ = std::io::stderr().write_all(&line);
                kept.extend_from_slice(&line);
                line.clear();
            }
        }
        let status = self.held(child.wait().context("waiting for rustc"))?;
        let _ = std::fs::write(said, &kept);
        Ok(status.code().unwrap_or(1))
    }

    /// `rustc` with `args`, its standard error handed back and not passed on.
    fn run_held(&self, args: &[String]) -> HostResult<(i32, String)> {
        let rustc = self.invocation.borrow().rustc.clone();
        let ran = self.held(
            std::process::Command::new(&rustc)
                .args(args.iter().map(|arg| arg.as_str()))
                .stdout(std::process::Stdio::inherit())
                .output()
                .with_context(|| format!("running {}", rustc.to_string_lossy())),
        )?;
        let said = String::from_utf8_lossy(&ran.stderr).to_text();
        Ok((ran.status.code().unwrap_or(1), said))
    }

    fn eprint(&self, text: &str) {
        use std::io::Write;
        let _ = std::io::stderr().write_all(text.as_bytes());
    }

    fn record_dependencies(&self, inputs: &[PathBuf]) -> HostResult<()> {
        let Some(dep_info) = self.invocation.borrow().dep_info() else {
            return Ok(());
        };
        self.held(record_extra_dependencies(&dep_info, inputs))
    }
}
