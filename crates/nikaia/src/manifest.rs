//! `nikaia.toml`'s build switches, and the CLI overriding them for one build.
//!
//! ADR-037 D5 and [ADR-292](../../../docs/specification/adr/adr-292.md) D7 give
//! the same shape to all three settings: the manifest carries them, because
//! they are properties of a *project* rather than of an invocation and a
//! committed value is one a reviewer sees; a flag overrides for a single build,
//! which is what a benchmark and a bug hunt need.
//!
//! Nothing here decides what a setting *means* - `emit::Build` and
//! `emit::Ordering` own that, and get handed a string either way. This module
//! only answers "which string", and does it once per run so that two places
//! cannot resolve the same setting differently.
//!
//! It also reads the rest of the manifest, for
//! [ADR-002](../../../docs/specification/adr/adr-002.md) D1's translation into
//! a `Cargo.toml`: `[package]`, `[dependencies]` and the per-target codegen
//! tables `[build.<target>]`. One reader, because a manifest read twice is a
//! manifest that can be understood two ways.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::refused;

// **Every decision the manifest makes is Nikaia** (`tools/manifest.nika`,
// ADR-294): which `[build]` keys exist, have moved or are withdrawn, which
// machines and keys `[build.<target>]` may carry, which shape a dependency
// is, and the `ManifestFile` the answers make (MF). The `toml` crate stays
// here, behind the adapter (ADR-294): this module reads the file, hands the
// document over as `ManifestItem`s of plain text, and keeps the readers'
// signatures for the callers.
use nikaia_compiler::{directories, manifest as decide};

/// Where a `nikaia.toml` was found, and what it said: `tools/manifest.nika`'s
/// `ManifestFile`, and the `Dependency` map derived from it once.
///
/// Absent outside a project, which is not an error: a single `.nika` file
/// compiles with the built-in defaults and the flags, and littering a manifest
/// into someone's directory to make that work would be the wrong trade.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    file: decide::ManifestFile,
    dependencies: BTreeMap<String, Dependency>,
}

impl Default for Manifest {
    fn default() -> Manifest {
        Manifest {
            file: decide::manifest_empty(),
            dependencies: BTreeMap::new(),
        }
    }
}

/// One entry of `[dependencies]`, and which of the three shapes it is
/// (`tools/manifest.nika`'s `ManifestDependency`, in `toml`'s words).
///
/// The distinction is the whole of the translation: a native Rust crate is
/// passed to Cargo exactly as written (ADR-002 D1), a Nikaia package **by path**
/// is read as part of this program
/// ([ADR-286](../../../docs/specification/adr/adr-286.md) D15), and a Nikaia
/// package named any other way is something nothing has decided yet.
#[derive(Debug, Clone, PartialEq)]
pub enum Dependency {
    /// `regex = { type = "rust", version = "1.5" }` - the value with `type`
    /// removed, which is what Cargo is handed.
    Rust(toml::Value),
    /// `http = { path = "../http" }` - a Nikaia package, where it is.
    ///
    /// **The key is the name** a `use` writes, and the path says only where it
    /// comes from (ADR-286 D15 rule 1): two libraries that both want to be `http`
    /// are the consumer's to name apart, which is the authority
    /// [ADR-286](../../../docs/specification/adr/adr-286.md) D12 gives them anyway.
    /// Relative to the manifest's own directory, because that is the only
    /// interpretation that survives the project being checked out somewhere else.
    Path(PathBuf),
    /// `http_server = "1.2"` - a Nikaia package by version: the entry Cargo is
    /// handed to find it, its renaming to the crate `nikaia_http_server`
    /// ([ADR-286](../../../docs/specification/adr/adr-286.md) D23, D24).
    Nikaia(toml::Value),
}

/// A refusal from `tools/manifest.nika`, in the words it gave.
fn refusal(thrown: nikaia_std::error::Thrown<nikaia_compiler::Refused>) -> anyhow::Error {
    refused!("{thrown}")
}

impl Manifest {
    /// Read the manifest governing `input`, if there is one.
    ///
    /// The search is the one the build cache already does - `Layout::resolve`
    /// walks to the nearest `nikaia.toml` at or above the input's directory -
    /// so a file cannot be cached as part of one project and compiled with
    /// another's switches. One root-finder, deliberately.
    pub fn find(input: &Path) -> Result<Manifest> {
        let layout = layout_of(input);
        if !layout.in_project {
            return Ok(Manifest::default());
        }
        Manifest::read(&layout.root.join("nikaia.toml"))
    }

    /// Read a manifest at a known path. The project build already knows where
    /// the root is, and searching again from there could only find a different
    /// answer.
    ///
    /// A `crate` directory of a project (ADR-286 D40) without one has its
    /// project's (`manifest_of_a_crate`).
    pub fn read(path: &Path) -> Result<Manifest> {
        let beside = path.parent().and_then(crate_of);
        if let (Some((dir, project)), false) = (&beside, path.is_file()) {
            return Manifest::of_a_crate(dir, project);
        }
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let mut manifest = Manifest::parse(&text)
            .with_context(|| format!("in {}", path.display()))
            .map_err(|e| refused!("{e:#}"))?;
        manifest.file.root = path.parent().map(Path::to_path_buf);
        manifest.file.crate_of = beside.map(|(dir, project)| path_in(&dir, &project));
        manifest
            .fetch_git(path)
            .with_context(|| format!("in {}", path.display()))
            .map_err(|e| refused!("{e:#}"))?;
        // The ledger `[package] described` names is there (#1976).
        decide::manifest_described_at(&manifest.file)
            .map_err(refusal)
            .with_context(|| format!("in {}", path.display()))
            .map_err(|e| refused!("{e:#}"))?;
        // `[directories]` names directories and kinds there are (NK1443).
        match directories::directories_refused(
            &manifest.file,
            &path.to_string_lossy(),
            &text,
            &mut |dir: &Path| dir.is_dir(),
        ) {
            Some(said) => Err(refused!("{said}")),
            None => Ok(manifest),
        }
    }

    /// `manifest_of_a_crate` over the manifest of `project`, whose relative
    /// paths are read from there.
    fn of_a_crate(dir: &Path, project: &Path) -> Result<Manifest> {
        let around = Manifest::read(&project.join("nikaia.toml"))?;
        let dependencies = around
            .dependencies
            .into_iter()
            .map(|(name, value)| {
                let value = match value {
                    Dependency::Path(path) => Dependency::Path(project.join(path)),
                    Dependency::Rust(value) => {
                        Dependency::Rust(crate::project::rooted(&value, project))
                    }
                    by_version => by_version,
                };
                (name, value)
            })
            .collect();
        Ok(Manifest {
            file: decide::manifest_of_a_crate(&around.file, project, &path_in(dir, project)),
            dependencies,
        })
    }

    /// **The packages by `git`, fetched** (ADR-registry-v2 D10, #2958):
    /// `project_git_resolve` fetches and checks them against the pins of
    /// the manifest's `nikaia.lock`, and each is from then on a
    /// `Dependency::Path` to where it was fetched. The pins it answers are
    /// written back where it says so. `Manifest::parse` alone, with no file
    /// and so no lock, leaves them as it read them.
    fn fetch_git(&mut self, path: &Path) -> Result<()> {
        if self.file.dependencies.values().all(|d| d.git.is_none()) {
            return Ok(());
        }
        use nikaia_compiler::project_git;
        use orchestrator::cache::{GitPin, Layout, Lockfile};
        let lock_path = Layout::resolve(path).lock;
        let mut lock = Lockfile::load(&lock_path, env!("NIKAIA_RUSTC_VERSION"))?;
        let recorded: BTreeMap<String, project_git::ProjectGitPin> = lock
            .git
            .iter()
            .map(|(name, pin)| {
                let pin = project_git::ProjectGitPin {
                    url: pin.url.to_text(),
                    rev: pin.rev.to_text(),
                    subdir: pin.subdir.to_text(),
                    hash: pin.hash.to_text(),
                };
                (name.to_text(), pin)
            })
            .collect();
        let resolved = nikaia_std::rt::exec::block_on(project_git::project_git_resolve(
            &self.file,
            &recorded,
            &Layout::user_cache_dir(),
        ))
        .map_err(refusal)?;
        for (name, dir) in resolved.dirs.iter() {
            self.dependencies
                .insert(name.clone(), Dependency::Path(dir.clone()));
        }
        let pins: BTreeMap<std::string::String, GitPin> = resolved
            .pins
            .iter()
            .map(|(name, pin)| {
                let pin = GitPin {
                    url: pin.url.as_str().to_string(),
                    rev: pin.rev.as_str().to_string(),
                    subdir: pin.subdir.as_str().to_string(),
                    hash: pin.hash.as_str().to_string(),
                };
                (name.as_str().to_string(), pin)
            })
            .collect();
        if resolved.record && lock.git != pins {
            lock.git = pins;
            lock.save(&lock_path)?;
        }
        Ok(())
    }

    /// Whether this manifest says anything about how to build
    /// (`manifest_has_build_section`).
    pub fn has_build_section(&self) -> bool {
        decide::manifest_has_build_section(&self.file)
    }

    /// `[package]`, `[dependencies]`, `[build]` and the `[build.<target>]`
    /// codegen tables: the document as `ManifestItem`s, read by
    /// `manifest_parse`.
    pub fn parse(text: &str) -> Result<Manifest> {
        let document: toml::Value = toml::from_str(text).context("this is not valid TOML")?;
        let file = decide::manifest_parse(&items_of(&document)).map_err(refusal)?;
        let dependencies = file
            .dependencies
            .iter()
            .map(|(name, declared)| (name.clone(), dependency_of(declared)))
            .collect();
        Ok(Manifest { file, dependencies })
    }

    /// The project root - the directory the manifest sits in.
    pub fn root(&self) -> Option<&Path> {
        self.file.root.as_deref()
    }

    /// What this manifest says that the compiler no longer reads, and where it
    /// went. One line each, for a build to print once.
    pub fn notes(&self) -> &[String] {
        &self.file.notes
    }

    /// `[package] name`, which becomes the Cargo package and the binary's name.
    pub fn package_name(&self) -> Option<&str> {
        self.file.name.as_deref()
    }

    /// `[package] version`, `0.0.0` where the project does not say.
    pub fn package_version(&self) -> &str {
        &self.file.version
    }

    /// **`[package] within = "std"`** (#1976): the package is checked as part
    /// of `std`.
    pub fn within_std(&self) -> bool {
        self.file.within.is_some()
    }

    /// **`[package] described`** (#1976): the ledger the package is also
    /// checked against, resolved against the manifest's directory.
    pub fn described(&self) -> Option<PathBuf> {
        decide::manifest_described_at(&self.file).ok().flatten()
    }

    /// What `tools/manifest.nika` read, for a reader in Nikaia.
    pub fn file(&self) -> &decide::ManifestFile {
        &self.file
    }

    /// Everything `[dependencies]` declared, in the order Cargo will see it.
    pub fn dependencies(&self) -> &BTreeMap<String, Dependency> {
        &self.dependencies
    }

    /// **The Cargo crate dependency `name` is already lowered into**, where
    /// its entry says `crate = "…"` (ADR-toolchain-package-reach-v1 D1).
    pub fn dependency_crate(&self, name: &str) -> Option<String> {
        self.file.dependencies.get(name)?.lowered.clone()
    }

    /// **The Rust crates this build declares**, under the name a program writes
    /// (`manifest_foreign_crates`, ADR-rust-boundary-1 D1).
    pub fn foreign_crates(&self) -> std::collections::BTreeSet<String> {
        decide::manifest_foreign_crates(&self.file)
    }

    /// `[library.<name>]`: each library's name and its `pkg-config` name
    /// (ADR-324 D2).
    pub fn libraries(&self) -> &BTreeMap<String, String> {
        &self.file.libraries
    }

    /// The codegen table a build for one machine uses, under `--release`
    /// (`release`) or not: `manifest_codegen_for`'s, as values. Empty where
    /// the manifest is silent and the build is no release.
    pub fn codegen_for(&self, target: &str, release: bool) -> BTreeMap<String, toml::Value> {
        decide::manifest_codegen_for(&self.file, target, release)
            .iter()
            .map(|(key, text)| (key.clone(), value_of(text)))
            .collect()
    }

    /// What the manifest's `[build]` says for `key`, else the built-in
    /// default: a default that overrode the manifest would make a committed
    /// switch a suggestion. A flag beats both (ADR-037 D5), which is
    /// `project_settings_resolve`'s.
    pub fn setting<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.file.build.get(key).map_or(default, String::as_str)
    }
}

/// `dir`, canonical, and the project it is a `crate` of (ADR-286 D40), if any.
pub fn crate_of(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let dir = dir.canonicalize().ok()?;
    let project =
        directories::directories_crate_above(&dir, &mut |root: &Path| directories_of(root))?;
    Some((dir, project))
}

/// The path of `dir` in the project above it, as `[directories]` writes it.
fn path_in(dir: &Path, project: &Path) -> String {
    dir.strip_prefix(project)
        .unwrap_or(dir)
        .to_string_lossy()
        .to_text()
}

/// `Layout::resolve`, where a `crate` directory of a project (ADR-286 D40) is
/// a root of its own: the store is the project's, and so is the lock where
/// the directory has no manifest.
pub fn layout_of(input: &Path) -> orchestrator::cache::Layout {
    use orchestrator::cache::Layout;
    let Some((dir, project)) = input.parent().and_then(crate_of) else {
        return Layout::resolve(input);
    };
    let mut layout = Layout::resolve(&project.join("nikaia.toml"));
    if dir.join("nikaia.toml").is_file() {
        layout.lock = dir.join("nikaia.lock");
    }
    layout.root = dir;
    layout
}

/// **The units `cache`'s lock names whose file is gone** (#6241), `built` never
/// among them: `directories_units_gone`'s, over the directory of the lock's
/// project, or of a file outside every project.
pub fn units_gone(
    layout: &orchestrator::cache::Layout,
    cache: &orchestrator::cache::Cache,
    built: &str,
) -> Vec<String> {
    let project = match layout.lock.parent() {
        Some(dir) if layout.in_project => dir,
        _ => &layout.root,
    };
    let units: Vec<String> = cache
        .lockfile()
        .units
        .keys()
        .map(|unit| unit.to_text())
        .collect();
    directories::directories_units_gone(&units, built, &directories_of(project), &mut |path| {
        project.join(path).is_file()
    })
}

/// The rows of `[directories]` in the `nikaia.toml` of `root`, or none.
pub fn directories_of(root: &Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root.join("nikaia.toml")).unwrap_or_default();
    Manifest::parse(&text)
        .map(|manifest| manifest.file.directories)
        .unwrap_or_default()
}

/// The sections `compiler/manifest.nika` reads (`[allow.packages]` as its
/// own), their entries, and the keys
/// of an entry that is a table, in the file's order: the document in plain
/// words. Whether `--target` takes a `[build.<target>]` name is
/// `emit::Target::parse`'s answer, handed over as `machine`.
fn items_of(document: &toml::Value) -> Vec<decide::ManifestItem> {
    let mut items = Vec::new();
    for section in [
        "package",
        "dependencies",
        "library",
        "build",
        "features",
        "rust-library",
        "allow",
        "allow.packages",
        "trust",
        "races",
        "directories",
    ] {
        // `[allow.packages.NAME]` is one level deeper than the reader looks:
        // its tables are handed over as the section `allow.packages`
        // (ADR-raw-sinks-1 D5).
        let found = match section {
            "allow.packages" => document
                .get("allow")
                .and_then(|allow| allow.get("packages")),
            _ => document.get(section),
        };
        let Some(value) = found else {
            continue;
        };
        items.push(item(section, "", "", value, false));
        for (name, entry) in value.as_table().into_iter().flatten() {
            let machine =
                section == "build" && entry.is_table() && crate::emit::Target::parse(name).is_ok();
            items.push(item(section, name, "", entry, machine));
            for (key, inner) in entry.as_table().into_iter().flatten() {
                items.push(item(section, name, key, inner, false));
            }
        }
    }
    items
}

fn item(
    section: &str,
    name: &str,
    key: &str,
    value: &toml::Value,
    machine: bool,
) -> decide::ManifestItem {
    decide::ManifestItem {
        section: section.to_text(),
        name: name.to_text(),
        key: key.to_text(),
        table: value.is_table(),
        text: value.to_text(),
        word: value.as_str().map(str::to_text),
        integer: value.as_integer(),
        machine,
    }
}

/// A value from the text `toml` wrote of it (`ManifestItem::text`).
fn value_of(text: &str) -> toml::Value {
    let mut table: toml::Table =
        toml::from_str(&format!("v = {text}")).expect("a value's text reads back");
    table.remove("v").expect("the value is there")
}

/// The `Dependency` of a `ManifestDependency`: a Rust crate's table without
/// its `type`, Nikaia's word about which ecosystem the name belongs to, which
/// Cargo would reject as an unknown key.
fn dependency_of(declared: &decide::ManifestDependency) -> Dependency {
    let value = value_of(&declared.text);
    match (declared.shape, &declared.path) {
        (decide::DependencyShape::Rust, _) => {
            let mut table = value
                .as_table()
                .cloned()
                .expect("a value with a `type` key is a table");
            table.remove("type");
            Dependency::Rust(toml::Value::Table(table))
        }
        (decide::DependencyShape::Path, Some(path)) => Dependency::Path(PathBuf::from(path)),
        _ => Dependency::Nikaia(declared.cargo.as_deref().map(value_of).unwrap_or(value)),
    }
}
