#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/modules.rs
//
// A program is more than one file, and **a package is a directory**
// (Part I, 9.1; ADR-286 D1).
//
// The files of a package see one another with no `use` at all: they share one
// namespace, so a name declared in any of them can be written in any other. What
// the package offers outward is whatever says `pub`, in whichever file it is
// declared - which is what keeps a library's internal file layout from being its
// public surface.
//
// What this does is **resolution**, and resolution is the one thing ADR-grammar-lowering-v1 D2
// said Stage 0 does not do: the lowering is name for name, and nothing looks a
// name up. That stays true of the *emitter* - what changes is that the compiler
// knows which files take part, and hands the emitter each of them in turn.
//
// The shape it produces is the plainest one the language below has: **one crate
// root**, with every file's items in it. No `mod`, no `use super::*`, nothing to
// resolve - because one namespace in this language is one namespace in that one.
// Two files declaring the same name is refused here rather than left to `rustc`,
// which would report it about a file nobody wrote (Part III, C.1).
//
// **Which files** is the directory and not the `use` lines. A `use` names another
// package (ADR-286 D10), and depending on one is not built (ADR-286), so a
// `use` that is not `std`'s is refused with what to do instead.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::ast::{Item, Span};
use crate::parser::{self, Parsed};
use nikaia_compiler::modules::{
    self as collecting, ModulesHost, ModulesLedgerHost, ModulesRefusal, ModulesUnit,
};
use nikaia_compiler::source_place::{SourceOrigin, source_functions};
use nikaia_std::error::Thrown;
use nikaia_std::rt::exec::block_on;
use std::cell::RefCell;

/// One file of a package.
pub struct Unit {
    /// The package this file belongs to, as a **consumer** would write it -
    /// and `None` for every file of the program being built, whose names are
    /// the program's own.
    ///
    /// It is not the file stem any more. A file is not a unit of naming
    /// (ADR-286 D1), so nothing about a name says which file it came from; the
    /// field stays because a package that arrives by path will fill it in
    /// (ADR-286 D15), and that is the same qualification one level up.
    pub package: Option<String>,
    /// Whether that package is a directory of the project (ADR-286 D37), so
    /// its files are the project's to emit, prove and test.
    pub inside: bool,
    /// The path of that directory's `mod` below the crate's root (ADR-286
    /// D38), empty where there is none.
    pub module: String,
    /// The word the build has for each package a `use` writes as a path.
    pub paths: BTreeMap<String, String>,
    /// The package names **inside this file** that are another word for a
    /// package this build already has a word for - see
    /// [`Dependency::renames`]. Empty for every file of the program itself,
    /// whose words are this build's by definition.
    pub renames: BTreeMap<String, String>,
    pub path: PathBuf,
    pub source: String,
    pub parsed: Parsed,
    /// **The file as the build proves it** (ADR-prover-loops-v1 D18): where
    /// `nikaia test` turned its `test` blocks into functions, the parse
    /// with them left in, which the walks prove and hand to `parsed`.
    pub proved: Option<Parsed>,
    /// How wide the spreads of its calls are, as far as the checker has said
    /// (ADR-call-spread-v1 D1): `parsed` holds those calls written out.
    pub spreads: parser::Spreads,
}

impl Unit {
    /// How a consumer writes a name from this file: `http::serve` for another
    /// package, and plain `serve` inside the program's own.
    pub fn qualify(&self, name: &str) -> String {
        // In Nikaia (`tools/modules.nika`, M3a).
        collecting::modules_qualify(self.package.as_deref(), name)
    }

    /// Whether the file belongs to a package built somewhere else: one of a
    /// dependency, and none of a directory of the project (ADR-286 D38).
    pub fn foreign(&self) -> bool {
        self.package.is_some() && !self.inside
    }
}

/// The `use` lines of `parsed` in the build's words for the project's
/// directories (`modules_paths_as_words`): the first thing done after every
/// parse of a unit's file, whose `paths` they are.
fn worded(parsed: &mut Parsed, paths: &BTreeMap<String, String>) {
    if paths.is_empty() {
        return;
    }
    let interner = &parsed.interner;
    collecting::modules_paths_as_words(&mut parsed.program.items, interner, paths, &mut |text| {
        interner.intern_string(text)
    });
    parsed.aliases = nikaia_compiler::parsed_tree::aliases_of(&parsed.program.items, interner);
}

/// A package this program depends on: the name a `use` writes, and where it is
/// ([ADR-286](../../../docs/specification/adr/adr-286.md) D15). Declared in
/// `tools/project_members.nika`, which finds them (P4a).
pub use nikaia_compiler::project_members::ProjectMembersDependency as Dependency;

/// **The files an editor has open** (#1347): a path, as shown, to the text
/// the editor holds, read instead of the file. Every build but `nikaia lsp`'s
/// passes it empty.
pub type Open = BTreeMap<String, String>;

/// Every file of the package the entry belongs to, entry first
/// (`modules_collect_with`, `tools/modules.nika`, M3a).
pub fn collect(entry: &Path) -> Result<Vec<Unit>> {
    collect_with(entry, &[], &Open::new())
}

/// The same, with the packages this program depends on
/// ([ADR-286](../../../docs/specification/adr/adr-286.md) D15), their files
/// after the program's own (`modules_collect_with`).
pub fn collect_with(entry: &Path, dependencies: &[Dependency], open: &Open) -> Result<Vec<Unit>> {
    let host = Parsing::default();
    host.units(
        block_on(collecting::modules_collect_with(
            entry,
            dependencies,
            open,
            &host,
        )),
        dependencies,
    )
}

/// A test program alone and the packages it depends on
/// (`modules_collect_file`, ADR-testing-v1 D5, #972).
pub fn collect_program_test(
    entry: &Path,
    dependencies: &[Dependency],
    open: &Open,
) -> Result<Vec<Unit>> {
    let host = Parsing::default();
    host.units(
        block_on(collecting::modules_collect_file(
            entry,
            dependencies,
            false,
            open,
            &host,
        )),
        dependencies,
    )
}

/// The entry and nothing beside it - a `.nika` file compiled on its own
/// (`modules_collect_file`): outside a project a directory is not a package.
/// `dependencies` are the official packages it takes in (ADR-338 D3).
pub fn collect_one(entry: &Path, dependencies: &[Dependency], open: &Open) -> Result<Vec<Unit>> {
    let host = Parsing {
        alone: true,
        ..Parsing::default()
    };
    host.units(
        block_on(collecting::modules_collect_file(
            entry,
            dependencies,
            true,
            open,
            &host,
        )),
        dependencies,
    )
}

/// **What collecting a program's files asks of the compiler** (M3a): the
/// files parsed and kept here, by number, until the walk in
/// `tools/modules.nika` has found them all; and the refusal of the one that
/// did not parse, which the walk throws as `ModulesRefusal::Parse`.
#[derive(Default)]
struct Parsing {
    parsed: RefCell<Vec<Option<Parsed>>>,
    failed: RefCell<Option<anyhow::Error>>,
    /// Whether the entry is compiled on its own, in no package; what it
    /// depends on is a package all the same.
    alone: bool,
}

/// **What each file was read as** (ADR-source-place-v1): the path and the
/// package's root are `modules_origin`'s, and each package's manifest is read
/// once.
#[derive(Default)]
pub(crate) struct Origins {
    packages: BTreeMap<PathBuf, Package>,
}

impl Origins {
    /// Writes into `parsed` what it was read as.
    pub(crate) fn place(&mut self, parsed: &mut Parsed, path: &Path, source: &str, alone: bool) {
        let (file, root) = collecting::modules_origin(path, alone);
        let package = match root {
            None => Default::default(),
            Some(root) => self
                .packages
                .entry(root)
                .or_insert_with_key(|root| package_of(root))
                .clone(),
        };
        parsed.origin = SourceOrigin {
            file: package.stands.unwrap_or(file),
            package: package.name,
            version: package.version,
            source: String::from(source),
            functions: source_functions(&parsed.program.items),
        };
    }
}

/// A package as a place in it names it.
#[derive(Clone, Default)]
struct Package {
    name: String,
    version: String,
    /// The file its one file is a copy of (`modules_stands`).
    stands: Option<String>,
}

/// The name and the version the manifest in `root` writes; the parse alone,
/// since whoever reads the project has reported what is wrong with it.
fn package_of(root: &Path) -> Package {
    let Ok(text) = std::fs::read_to_string(root.join("nikaia.toml")) else {
        return Package::default();
    };
    let Ok(manifest) = crate::manifest::Manifest::parse(&text) else {
        return Package::default();
    };
    let name = manifest.package_name().unwrap_or_default();
    if let [file, name, version] = &collecting::modules_stands(&text, name)[..] {
        return Package {
            name: name.clone(),
            version: version.clone(),
            stands: Some(file.clone()),
        };
    }
    Package {
        name: String::from(name),
        version: String::from(manifest.package_version()),
        stands: None,
    }
}

/// The same file parsed again stands where it stood, with the names of its
/// own interner.
fn placed_again(again: &mut Parsed, was: &Parsed) {
    placed_at(again, &was.origin);
}

/// The file stands at `origin`, with the names of its own interner.
fn placed_at(again: &mut Parsed, origin: &SourceOrigin) {
    again.origin = SourceOrigin {
        functions: source_functions(&again.program.items),
        ..origin.clone()
    };
}

impl ModulesHost for Parsing {
    fn parse_unit(&self, path: &Path, source: &str, package: Option<&str>) -> Option<i64> {
        // A parse error is a finding, rendered here where the path is known;
        // any other failure keeps the path as its context. Either way it
        // keeps its type, which is what says this is a refusal of the program
        // rather than a failure of this compiler (`diagnostics::Refused`).
        // Its text tiers wait for the package's other files (`units`).
        match parser::parse_unrefined(source) {
            Ok(mut parsed) => {
                parsed.package = package.map(String::from);
                // A package's files are its `src/*.nika` (`modules_package_at`).
                parsed.package_root = package
                    .and_then(|_| path.parent()?.parent())
                    .map(Path::to_path_buf);
                let mut kept = self.parsed.borrow_mut();
                kept.push(Some(parsed));
                Some(kept.len() as i64 - 1)
            }
            Err(error) => {
                *self.failed.borrow_mut() = Some(a_parse_refusal(path, source, error));
                None
            }
        }
    }

    fn declared(&self, unit: i64) -> Vec<(String, Span)> {
        declared_at(self.kept(unit).as_ref().expect(KEPT))
    }

    fn uses(
        &self,
        unit: i64,
        at: &Path,
        source: &str,
        usable: &nikaia_compiler::modules::ModulesUsable,
        alone: bool,
    ) -> nikaia_compiler::modules::ModulesUses {
        let parsed = self.kept(unit);
        let parsed = parsed.as_ref().expect(KEPT);
        nikaia_compiler::modules::modules_uses(
            &parsed.interner,
            &parsed.program.items,
            usable,
            alone,
            source,
            &mut |package: &str| {
                at.parent()
                    .map(|dir| dir.join(format!("{package}.nika")))
                    .is_some_and(|path| path.is_file())
            },
            &mut || {
                nikaia_compiler::directories::directories_around(at, &mut |root: &Path| {
                    crate::manifest::directories_of(root)
                })
            },
        )
    }

    fn foreign_crates(&self, path: &Path) -> Vec<String> {
        crate::manifest::Manifest::read(path)
            .map(|manifest| manifest.foreign_crates().into_iter().collect())
            .unwrap_or_default()
    }
}

thread_local! {
    /// What [`inferred`] has under way or answered since its outermost call:
    /// `None` while a package is being inferred, so one that depends on itself
    /// ends. Emptied with that call, so a file changed since is read again.
    static INFERRED: RefCell<BTreeMap<PathBuf, Option<nikaia_compiler::ty::Ledger>>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// The ledger the package of `entry` infers for itself, from its own proofs.
fn inferred(entry: &Path) -> Option<nikaia_compiler::ty::Ledger> {
    let at = entry.canonicalize().ok()?;
    if let Some(known) = INFERRED.with(|all| all.borrow().get(&at).cloned()) {
        return known;
    }
    let outermost = INFERRED.with(|all| {
        let mut all = all.borrow_mut();
        all.insert(at.clone(), None);
        all.len() == 1
    });
    let read = crate::proofs::for_package(entry, || crate::project::read_file(entry));
    let ledger = read.ok().map(|(program, _)| (*program.contracts).clone());
    INFERRED.with(|all| match outermost {
        true => all.borrow_mut().clear(),
        false => drop(all.borrow_mut().insert(at, ledger.clone())),
    });
    ledger
}

impl ModulesLedgerHost for Parsing {
    fn read_beside(&self, path: &Path) -> Option<nikaia_compiler::ty::Ledger> {
        crate::contracts::read_beside(path)
    }

    fn this_compiler(&self) -> nikaia_compiler::ty::Ledger {
        crate::ledger_columns::ledger_empty()
    }

    fn inferred(&self, entry: &Path) -> Option<nikaia_compiler::ty::Ledger> {
        inferred(entry)
    }
}

/// A file the walk asks about is kept until `Parsing::units` takes it.
const KEPT: &str = "a parsed file is kept until the units are built";

impl Parsing {
    fn kept(&self, unit: i64) -> std::cell::Ref<'_, Option<Parsed>> {
        std::cell::Ref::map(self.parsed.borrow(), |kept| &kept[unit as usize])
    }

    /// The walk's files as `Unit`s, each with the file parsed for it; or its
    /// refusal, as the error it was before the move.
    fn units(
        &self,
        found: std::result::Result<Vec<ModulesUnit>, Thrown<ModulesRefusal>>,
        dependencies: &[Dependency],
    ) -> Result<Vec<Unit>> {
        let found = found.map_err(|thrown| match thrown.split().0 {
            ModulesRefusal::Parse => self
                .failed
                .borrow_mut()
                .take()
                .unwrap_or_else(|| anyhow::anyhow!("a file did not parse")),
            ModulesRefusal::Refused(why) => crate::diagnostics::refuse(why),
            ModulesRefusal::Unreadable { what, why } => anyhow::anyhow!(why).context(what),
            ModulesRefusal::Found {
                path,
                source,
                finding,
            } => a_finding(&path, &source, finding),
        })?;
        let mut kept = self.parsed.borrow_mut();
        let mut units: Vec<Unit> = found
            .into_iter()
            .map(|unit| Unit {
                package: unit.package,
                inside: unit.inside,
                module: unit.module,
                paths: unit.paths,
                renames: unit.renames,
                path: unit.path,
                source: unit.source,
                parsed: kept[unit.parsed as usize].take().expect(KEPT),
                proved: None,
                spreads: parser::Spreads::new(),
            })
            .collect();
        for unit in &mut units {
            worded(&mut unit.parsed, &unit.paths);
        }
        let mut origins = Origins::default();
        complete(&mut units, dependencies, self, |at, unit| {
            let alone = self.alone && unit.package.is_none();
            origins.place(&mut unit.parsed, &unit.path, &unit.source, alone);
            // **The copy a build lowers stands where its file does** (#510): a
            // test program and a loose file are built in a project of their own.
            if let (0, Some(shown)) = (at, crate::project::shown_as()) {
                let shown = PathBuf::from(shown.as_str());
                origins.place(&mut unit.parsed, &shown, &unit.source, false);
            }
        })?;
        Ok(units)
    }
}

/// A file's path and the bytes of its syntax tree (`check_tree_file`).
pub type Tree = (String, Vec<u8>);

thread_local! {
    /// The trees [`with_trees`] keeps, `None` where none are asked for.
    static TREES: RefCell<Option<Vec<Tree>>> = const { RefCell::new(None) };
}

/// `run`, and where `asked` the syntax tree of each file of the program it
/// reads (`check --tree`, ADR-check-tree-v1). A lowering that did not ask
/// keeps none for one around it.
pub fn with_trees<R>(asked: bool, run: impl FnOnce() -> R) -> (R, Vec<Tree>) {
    let outer = TREES.with(|kept| kept.replace(asked.then(Vec::new)));
    let out = run();
    let trees = TREES.with(|kept| kept.replace(outer));
    (out, trees.unwrap_or_default())
}

/// The bytes of the tree of `parsed`, read from `source` (ADR-check-tree-v1
/// D9).
fn tree_of(path: &str, parsed: &Parsed, source: &str) -> Vec<u8> {
    nikaia_compiler::check_tree::check_tree_file(
        path,
        &parsed.program,
        &parsed.interner,
        &parsed.expr_spans,
        source,
    )
}

/// The tree of a file on its own, which is parsed for it and let go
/// (`lower-std --tree`, ADR-check-tree-v1 D8).
pub(crate) fn tree_alone(path: &str, source: &str) -> Result<Vec<u8>> {
    let refused = |error| a_parse_refusal(Path::new(path), source, error);
    let mut parsed = parser::parse_unrefined(source).map_err(refused)?;
    parser::complete_package(&mut [&mut parsed]).map_err(|(_, error)| refused(error))?;
    Ok(tree_of(path, &parsed, source))
}

/// The trees of `units`, where they are asked for: from before the text
/// tiers, which write into the types what the program does not say.
fn keep_trees(units: &[Unit]) {
    TREES.with(|kept| {
        if let Some(trees) = kept.borrow_mut().as_mut() {
            trees.extend(units.iter().map(|unit| {
                let path = unit.path.display().to_text();
                let tree = tree_of(&path, &unit.parsed, &unit.source);
                (path, tree)
            }));
        }
    });
}

/// **The files of a build completed, once all of them are parsed**: their
/// grammars, and each package's text tiers
/// ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D17, #956).
/// Between the two their trees are kept. `placed` writes into each file what
/// it was read as, the copies too.
fn complete(
    units: &mut Vec<Unit>,
    dependencies: &[Dependency],
    host: &Parsing,
    mut placed: impl FnMut(usize, &mut Unit),
) -> Result<()> {
    complete_grammars(units, dependencies)?;
    for (at, unit) in units.iter_mut().enumerate() {
        placed(at, unit);
    }
    keep_trees(units);
    refine_groups(units, dependencies, host);
    Ok(())
}

/// What each file says of the others' grammars, and the copies of a library's
/// grammar a package calls with its types.
fn complete_grammars(units: &mut Vec<Unit>, dependencies: &[Dependency]) -> Result<()> {
    // **What a file says of the others' grammars** (#3583), once all the
    // files of its package are parsed.
    let ranges = groups(units);
    let called: Vec<Vec<Option<String>>> = ranges
        .iter()
        .map(|of| {
            ranges
                .iter()
                .map(|range| called_by(&units[of.start], units[range.start].package.as_ref()?))
                .collect()
        })
        .collect();
    // The program's own files name none of the packages read only for
    // the copies it holds (#5085).
    let unnamed: Vec<Vec<bool>> = ranges
        .iter()
        .map(|of| {
            let own = units[of.start].package.is_none();
            let beneath = |name: &String| {
                let mut all = dependencies.iter();
                all.any(|dependency| dependency.beneath && dependency.name == *name)
            };
            ranges
                .iter()
                .map(|range| own && units[range.start].package.as_ref().is_some_and(beneath))
                .collect()
        })
        .collect();
    let tests: Vec<Vec<bool>> = ranges
        .iter()
        .map(|of| {
            ranges
                .iter()
                .map(|range| tests_of(&units[of.start], &units[range.start]))
                .collect()
        })
        .collect();
    let mut packages = Vec::new();
    let mut left = &mut units[..];
    let named = called.into_iter().zip(unnamed).zip(tests);
    for (range, ((called, unnamed), tests)) in ranges.iter().zip(named) {
        let (these, rest) = left.split_at_mut(range.len());
        left = rest;
        let files = these.iter_mut().map(|unit| &mut unit.parsed).collect();
        packages.push(parser::PackageFiles {
            files,
            called,
            unnamed,
            tests,
        });
    }
    let completed = parser::complete_packages(&mut packages);
    drop(packages);
    let copied = completed.map_err(|((package, file), error)| {
        let unit = &units[ranges[package].start + file];
        a_parse_refusal(&unit.path, &unit.source, error)
    })?;
    // A copy of a library's grammar is a file of the package that calls
    // it, after its own; the last package first, so the places hold.
    let read: Vec<(PathBuf, String, parser::Spreads)> = copied
        .iter()
        .map(|copy| &units[ranges[copy.from.0].start + copy.from.1])
        .map(|from| (from.path.clone(), from.source.clone(), from.spreads.clone()))
        .collect();
    for (copy, (path, source, spreads)) in copied.into_iter().zip(read).rev() {
        let of = &units[ranges[copy.package].start];
        let mut unit = Unit {
            package: of.package.clone(),
            inside: of.inside,
            module: of.module.clone(),
            paths: of.paths.clone(),
            renames: of.renames.clone(),
            path,
            source,
            parsed: copy.parsed,
            proved: None,
            spreads,
        };
        unit.parsed.package = of.parsed.package.clone();
        unit.parsed.package_root = of.parsed.package_root.clone();
        units.insert(ranges[copy.package].end, unit);
    }
    Ok(())
}

/// Each package's text tiers decided, its files together. The program's own
/// last: they read what the other packages' methods hand back, and those read
/// it off their ledgers (#4656).
fn refine_groups(units: &mut [Unit], dependencies: &[Dependency], host: &Parsing) {
    let (theirs, own): (Vec<_>, Vec<_>) = groups(units)
        .into_iter()
        .partition(|range| units[range.start].package.is_some());
    for range in theirs.into_iter().chain(own) {
        let beneath = match &units[range.start].package {
            Some(package) if !units[range.start].inside => {
                collecting::modules_views_beneath(package, dependencies, host)
            }
            own => beneath_of(units, own.as_ref()),
        };
        let mut files: Vec<&mut Parsed> = units[range]
            .iter_mut()
            .map(|unit| &mut unit.parsed)
            .collect();
        crate::text_tiers::refine_package(&mut files, beneath);
    }
}

/// **The files read again with their spreads as wide as the checker found
/// them** (ADR-call-spread-v1 D1, `spread.nika`): each call with one is
/// written out, and everything after the parse is decided on that.
fn read_spread(
    mut units: Vec<Unit>,
    found: Vec<parser::Spreads>,
    dependencies: &[Dependency],
) -> Result<Vec<Unit>> {
    let tested = units.iter().any(|unit| unit.proved.is_some());
    // A copy of a library's grammar is read with the file it is copied from
    // (ADR-specialization-1 D9), and made again of that.
    let mut by_file: BTreeMap<PathBuf, parser::Spreads> = BTreeMap::new();
    for (unit, found) in units.iter().zip(found) {
        by_file.entry(unit.path.clone()).or_default().extend(found);
    }
    // Each file stands where it stood; the entry comes first, so it wins.
    let origins: BTreeMap<PathBuf, SourceOrigin> = units
        .iter()
        .rev()
        .map(|unit| (unit.path.clone(), unit.parsed.origin.clone()))
        .collect();
    units.retain(|unit| unit.parsed.copied_from.is_none());
    for unit in &mut units {
        if let Some(found) = by_file.remove(&unit.path) {
            unit.spreads.extend(found);
        }
        let mut again = parser::parse_spread(&unit.source, &unit.spreads)
            .with_context(|| format!("{} with its spreads", unit.path.display()))?;
        worded(&mut again, &unit.paths);
        again.package = unit.parsed.package.take();
        again.package_root = unit.parsed.package_root.take();
        unit.parsed = again;
        unit.proved = None;
    }
    // These are the program's files now, and their trees stand for the ones
    // of the read before (ADR-check-tree-v1 D4).
    TREES.with(|kept| {
        if let Some(trees) = kept.borrow_mut().as_mut() {
            trees.clear();
        }
    });
    // So do their walks, which name the nodes by the numbers of this read
    // (ADR-check-walk-v1 D4).
    crate::proofs::walks_taken();
    complete(&mut units, dependencies, &Parsing::default(), |_, unit| {
        if let Some(origin) = origins.get(&unit.path) {
            placed_at(&mut unit.parsed, origin);
        }
    })?;
    Ok(match tested {
        true => with_tests_as_functions(units)?.0,
        false => units,
    })
}

/// What the methods of the packages among `units` hand back
/// (`tier_beneath_views`), for the files of `own`: the program's own, or one
/// directory of the project.
fn beneath_of(units: &[Unit], own: Option<&String>) -> BTreeMap<String, bool> {
    let theirs = units
        .iter()
        .filter(|unit| unit.package.is_some() && unit.package.as_ref() != own);
    crate::text_tiers::beneath_views(theirs.map(|unit| &unit.parsed))
}

/// What the package of `unit` calls the package the build calls `package`:
/// its own word for it where it has one, `None` for itself and for a package
/// whose word in the build is this package's word for another one.
fn called_by(unit: &Unit, package: &String) -> Option<String> {
    if unit.package.as_ref() == Some(package) {
        return None;
    }
    match unit.renames.iter().find(|(_, is)| *is == package) {
        Some((word, _)) => Some(word.clone()),
        None if unit.renames.contains_key(package) => None,
        None => Some(package.clone()),
    }
}

/// Whether `unit` is the program's and that program is one of the test programs
/// of the package `theirs` is a file of (`project_tests_tests_of`, ADR-testing-v1 D14).
fn tests_of(unit: &Unit, theirs: &Unit) -> bool {
    unit.package.is_none()
        && theirs.parsed.package_root.as_ref().is_some_and(|root| {
            nikaia_compiler::project_tests::project_tests_tests_of(root, &unit.path)
        })
}

/// **Whether the package at `root` offers what is copied where it is called**:
/// a grammar's rule that takes types, a function that hands its types on to
/// one, or a function that exists only as copies (#5012). A program that calls it holds the copy (ADR-specialization-1
/// D9), which reaches what the original reaches, so the package is lowered for
/// it with every item `pub`, as for the package's own tests (ADR-testing-v1 D17). The
/// refusal of a private name stays the checker's.
pub fn offers_typed_rules(root: &Path) -> bool {
    // A `crate` directory of a project holds its files itself (ADR-286 D40).
    let src = match crate::manifest::crate_of(root) {
        Some((dir, _)) => dir,
        None => root.join("src"),
    };
    let Ok(paths) = nikaia_compiler::sysroot_cache::sysroot_nika_in(&src) else {
        return false;
    };
    let files: Vec<Parsed> = paths
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .filter(|text| nikaia_compiler::grammar_types::grammar_types_may_be_copied(text))
        .filter_map(|text| parser::parse_unrefined(&text).ok())
        .collect();
    !files.is_empty() && parser::offers_typed_rules(&files)
}

/// A refusal of one file as it was parsed or completed, rendered here where
/// its path is known, and kept for `nikaia lsp`.
fn a_parse_refusal(path: &Path, source: &str, error: anyhow::Error) -> anyhow::Error {
    let shown_as = path.display().to_text();
    match crate::diagnostics::refused_finding(&error) {
        Some(finding) => {
            crate::diagnostics::collect_finding(&shown_as, finding);
            crate::diagnostics::refuse(
                crate::diagnostics::render_finding(finding, &shown_as, source)
                    .trim_end()
                    .to_text(),
            )
        }
        None => {
            crate::diagnostics::collect_refusal(&shown_as, &format!("{error:#}"), 0);
            error.context(shown_as)
        }
    }
}

/// The same rule for any set of files that is one package: a project's, and
/// `std`'s toolchain package (`sysroot::lower_compiler`), whose files were lowered
/// into one namespace without it - two private `a_call`s in two files were
/// read as one, and a call of the one met the other's parameters (found
/// moving `trust`'s walk into Nikaia, #125).
/// `files` holds each file's path, parse and text.
pub(crate) fn declared_once(files: &[(&Path, &Parsed, &str)]) -> Result<()> {
    // In Nikaia (`tools/modules.nika`, ADR-294, #125).
    let paths: Vec<String> = files
        .iter()
        .map(|(path, _, _)| path.display().to_text())
        .collect();
    let declared: Vec<Vec<(String, Span)>> = files
        .iter()
        .map(|(_, parsed, _)| declared_at(parsed))
        .collect();
    match nikaia_compiler::modules::declared_once(&paths, &declared) {
        Some((at, finding)) => Err(a_finding(
            &paths[at as usize],
            files[at as usize].2,
            finding,
        )),
        None => Ok(()),
    }
}

/// **A refusal of collecting that is a finding** (#1364): kept for
/// `nikaia lsp` at its place, rendered for `nikaia check`, like a parse error.
fn a_finding(
    path: &str,
    source: &str,
    finding: nikaia_compiler::findings::Finding,
) -> anyhow::Error {
    let finding = crate::ledger_columns::finding_of(finding);
    crate::diagnostics::collect_finding(path, &finding);
    crate::diagnostics::refuse(
        crate::diagnostics::render_finding(&finding, path, source)
            .trim_end()
            .to_text(),
    )
}

/// The names a file declares, each with its item: what one package's
/// namespace counts (`declared_at`, `tools/modules.nika`).
fn declared_at(parsed: &Parsed) -> Vec<(String, Span)> {
    nikaia_compiler::modules::declared_at(&parsed.interner, &parsed.program.items)
}

/// The runs of units that belong to one package, in the order they were read.
///
/// The units arrive grouped (`collect_with`), so this is a walk and not a sort.
fn groups(units: &[Unit]) -> Vec<std::ops::Range<usize>> {
    // In Nikaia (`tools/modules.nika`).
    nikaia_compiler::modules::groups(&packages_of(units))
        .into_iter()
        .map(|(from, to)| from as usize..to as usize)
        .collect()
}

/// Each unit's package, `None` for the program's own: what the Nikaia half
/// of the assembly reads of a unit.
fn packages_of(units: &[Unit]) -> Vec<Option<String>> {
    units.iter().map(|unit| unit.package.clone()).collect()
}

/// A whole program: one ledger, one Rust file, one source map.
pub struct Program {
    pub units: Vec<Unit>,
    /// **The name the entry file is said under, where it is not its path**
    /// (#510): `nikaia run f.nika` builds a copy in the cache, and a panic's
    /// location names `f.nika`, the file the author has open. `None` names
    /// every unit by its path.
    pub entry_shown_as: Option<String>,
    /// **What the manifest's described crates say about their boundary**
    /// ([ADR-rust-boundary-1](../../../docs/specification/adr/adr-rust-boundary-1.md) D1,
    /// [ADR-rust-boundary-1](../../../docs/specification/adr/adr-rust-boundary-1.md) D20): read by the
    /// emitter for one question, whether a call into one can fail. Empty
    /// outside a project and for a project that declares no crate.
    pub described: std::sync::Arc<nikaia_compiler::ty::Ledger>,
    /// One ledger for the project (Part III, 13.5), with every module's entries
    /// under the name a caller writes. Counted, as `described` is: every
    /// file of the program is lowered against the same one.
    pub contracts: std::sync::Arc<nikaia_compiler::ty::Ledger>,
    /// **Each dependency's ledger as that package itself wrote it**, before
    /// `absorb` qualified its keys and the types inside them.
    ///
    /// `contracts` above is the right ledger for the *program's* files and the
    /// wrong one for a package's own: absorbing turns `Request` into
    /// `http::Request`, in the key and in every signature that names it, and the
    /// package's own file writes the bare word as its author must
    /// ([ADR-286](../../../docs/specification/adr/adr-286.md) D11 gives no import
    /// to write). Checked against the absorbed one, a package's `[H: Handler]`
    /// found no trait and `answer(connection, handler)` was told its own
    /// `fn(Request) -> Response` is not a `fn(http::Request) -> http::Response` —
    /// a correct program refused, twice over
    /// ([Part III C.4](../../../docs/specification/30-nikaia-tooling.md)).
    ///
    /// **Kept rather than reconstructed.** Un-qualifying the absorbed ledger
    /// would be `absorb` run backwards, and an inverse that is nearly right is
    /// worse than none: this is the very ledger the package was inferred with, so
    /// there is nothing to get wrong.
    pub as_its_own: std::collections::BTreeMap<String, nikaia_compiler::ty::Ledger>,
    /// **What each directory of the project is lowered against** (ADR-286
    /// D38): its own names bare, and what it reaches as it is.
    pub lowered: BTreeMap<String, std::sync::Arc<nikaia_compiler::ty::Ledger>>,
    /// **The packages already lowered into a crate**
    /// ([ADR-toolchain-package-reach-v1](../../../docs/specification/adr/adr-toolchain-package-reach-v1.md)
    /// D2): no unit of theirs is read, their ledger is in `contracts`, and
    /// their names are packages' all the same.
    pub elsewhere: BTreeSet<String>,
    /// **The packages read only for the copies this program holds** (#5085):
    /// reached through another package, and named by no file of its own
    /// ([ADR-286](../../../docs/specification/adr/adr-286.md) D21).
    pub beneath: BTreeSet<String>,
    /// **The program's `test` blocks**, in the order `nikaia test` numbers
    /// them ([ADR-testing-v1](../../../docs/specification/adr/adr-testing-v1.md) D1). Empty
    /// in every build but a test build, which is the only one that keeps them.
    pub tests: Vec<TestCase>,
    /// **The program's own functions that pause only where their lambdas do**
    /// ([ADR-288](../../../docs/specification/adr/adr-288.md) D29), by key, with
    /// the code parameters that decide: each could promise `sync(f)`. Read by
    /// [`Program::could_promise`].
    pub paused_by_code: BTreeMap<String, Vec<String>>,
    /// **Why each of the program's own functions that can pause does**
    /// ([ADR-288](../../../docs/specification/adr/adr-288.md) D32): the calls
    /// that lead to a statement that pauses, its unit an index into
    /// [`Program::units`].
    pub pauses: BTreeMap<String, nikaia_compiler::modules::ModulesPause>,
    /// **The ledger pass over the program's own files, against `std` alone**
    /// (`crate::contracts::infer_package_checked`), kept where that is what it ran
    /// against - no described crate, no dependency - so the trust join of
    /// [`Program::emit_reading`] reads it rather than inferring the ledger a
    /// second time (#727). `None` where the library held more.
    pub own_checked: Option<Vec<crate::check::Checked>>,
    /// **What the check of a unit found, by its index in [`Program::units`]**,
    /// kept where that check asked exactly what the emitter's own would
    /// (`check::propagation_against`), so the emitter reads it rather than
    /// walking the unit again (#727).
    pub checked_facts: BTreeMap<usize, nikaia_compiler::check_facts::CheckFacts>,
    /// **The calls of a unit whose path from outside is checked where they
    /// run** ([ADR-raw-sinks-1](../../../docs/specification/adr/adr-raw-sinks-1.md)
    /// D7), by the id of the root each writes, with its index, opened as
    /// `Dir(".")` instead: what `raw-sinks = "warn"` lets through.
    pub raw_path_checks: BTreeMap<usize, BTreeMap<i64, i64>>,
    /// **The impls that keep each parameter of the program's own trait
    /// methods** ([ADR-277](../../../docs/specification/adr/adr-277.md) D17),
    /// each said with the statement that keeps it: what `NK1265` and a
    /// refused lending caller name. Every own trait method is a key.
    pub keepers: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

/// One `test "…" { … }` of the program, as `nikaia test` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCase {
    /// The title as written, escapes and all.
    pub title: String,
    pub path: PathBuf,
    /// The line the block starts on.
    pub line: usize,
    /// The number the test build runs it by: its place among all the
    /// program's tests, which a `--filter` does not change.
    pub number: usize,
}

/// The function a test build's entry dispatches from, before it takes `main`'s
/// place.
const DISPATCH: &str = "__nikaia_tests";

/// **A program's files, read and parsed, its ledger not yet inferred**
/// (#2395): all a build's cache key is made of (the sources and the paths
/// they are shown under), so a cache hit asks no more of it; a miss infers the
/// ledger from it ([`Gathered::infer`]).
pub struct Gathered {
    units: Vec<Unit>,
    foreign: crate::project::Foreign,
    tests: Vec<TestCase>,
}

impl Gathered {
    /// The files of [`Program::read_with_open`].
    pub fn with_open(entry: &Path, dependencies: &[Dependency], open: &Open) -> Result<Gathered> {
        Ok(Gathered {
            units: collect_with(entry, dependencies, open)?,
            foreign: foreign_beside(entry),
            tests: Vec::new(),
        })
    }

    /// The file of [`Program::read_one_open`].
    pub fn one_open(entry: &Path, dependencies: &[Dependency], open: &Open) -> Result<Gathered> {
        Ok(Gathered {
            units: collect_one(entry, dependencies, open)?,
            foreign: no_foreign(),
            tests: Vec::new(),
        })
    }

    /// The files of [`Program::read_program_test_open`].
    pub fn program_test_open(
        entry: &Path,
        dependencies: &[Dependency],
        open: &Open,
    ) -> Result<Gathered> {
        Ok(Gathered {
            units: collect_program_test(entry, dependencies, open)?,
            // The package's Rust crates and their descriptions (ADR-testing-v1 D5, #2955).
            foreign: foreign_beside(entry),
            tests: Vec::new(),
        })
    }

    /// The files of [`Program::read_for_tests_open`], each `test` block a
    /// function already.
    pub fn for_tests_open(
        entry: &Path,
        dependencies: &[Dependency],
        in_project: bool,
        open: &Open,
    ) -> Result<Gathered> {
        let (units, foreign) = match in_project {
            true => (
                collect_with(entry, dependencies, open)?,
                foreign_beside(entry),
            ),
            false => (collect_one(entry, dependencies, open)?, no_foreign()),
        };
        let (units, tests) = with_tests_as_functions(units)?;
        Ok(Gathered {
            units,
            foreign,
            tests,
        })
    }

    /// The paths of the files, as they were handed over.
    pub fn paths(&self) -> Vec<PathBuf> {
        self.units.iter().map(|unit| unit.path.clone()).collect()
    }

    /// The files as parsed.
    pub fn parsed(&self) -> impl Iterator<Item = &Parsed> {
        self.units.iter().map(|unit| &unit.parsed)
    }

    /// [`Program::sources`], of the files as read.
    pub fn sources(&self) -> Vec<&str> {
        self.units.iter().map(|u| u.source.as_str()).collect()
    }

    /// The files in two: what every build reads, and the ones only `nikaia
    /// test` does (`[directories]`, ADR-286 D40).
    pub fn sources_by_tests(&self, dependencies: &[Dependency]) -> (Vec<&str>, Vec<&str>) {
        let tests = |unit: &Unit| {
            unit.package.as_ref().is_some_and(|package| {
                let mut theirs = dependencies.iter().filter(|one| one.for_tests);
                theirs.any(|one| one.name == *package)
            })
        };
        let (theirs, every): (Vec<&Unit>, Vec<&Unit>) =
            self.units.iter().partition(|unit| tests(unit));
        (
            every.into_iter().map(|u| u.source.as_str()).collect(),
            theirs.into_iter().map(|u| u.source.as_str()).collect(),
        )
    }

    /// The package and the version each file is a part of, a line each, as
    /// `meta::here()` and `meta::package()` answer them.
    pub fn packages_read(&self) -> String {
        let said: Vec<String> = self
            .units
            .iter()
            .map(|unit| {
                let origin = &unit.parsed.origin;
                format!("{} {} {}", origin.file, origin.package, origin.version)
            })
            .collect();
        String::from(said.join("\n"))
    }

    /// [`Program::shown_paths`], the entry under `entry_shown_as`.
    pub fn shown_paths(&self, entry_shown_as: Option<&str>) -> Vec<String> {
        let paths: Vec<String> = self
            .units
            .iter()
            .map(|u| u.path.display().to_text())
            .collect();
        nikaia_compiler::modules::shown_paths(&paths, entry_shown_as)
    }

    /// **The ledger inferred** over the files, with the packages they depend
    /// on: the [`Program`].
    pub fn infer(self, dependencies: &[Dependency]) -> Result<Program> {
        let mut program = Program::of(self.units, dependencies, &self.foreign)?;
        program.tests = self.tests;
        Ok(program)
    }
}

impl Program {
    /// Parse every file, and infer the contracts of all of them together.
    ///
    /// Together, and not one at a time: `sync` is a fixpoint over the call
    /// graph (ADR-288), and a call graph that stops at a file boundary would
    /// give a different answer depending on which file was looked at first.
    /// 13.5 makes the ledger a pure function of the source tree, which is a
    /// promise about the tree and not about each file in it.
    pub fn read(entry: &Path) -> Result<Program> {
        Self::of(collect(entry)?, &[], &no_foreign())
    }

    /// The same, with the packages this program depends on
    /// ([ADR-286](../../../docs/specification/adr/adr-286.md) D15).
    pub fn read_with(entry: &Path, dependencies: &[Dependency]) -> Result<Program> {
        Self::read_with_open(entry, dependencies, &Open::new())
    }

    /// [`Program::read_with`], with the files an editor has open read as it
    /// holds them ([`Open`]).
    pub fn read_with_open(
        entry: &Path,
        dependencies: &[Dependency],
        open: &Open,
    ) -> Result<Program> {
        Gathered::with_open(entry, dependencies, open)?.infer(dependencies)
    }

    /// The entry compiled on its own - what `nikaia lower` outside a project is
    /// (see [`collect_one`]).
    pub fn read_one(entry: &Path) -> Result<Program> {
        Self::read_one_open(entry, &[], &Open::new())
    }

    /// [`Program::read_one`] over [`Open`], with the official packages the
    /// file takes in (ADR-338 D3).
    pub fn read_one_open(
        entry: &Path,
        dependencies: &[Dependency],
        open: &Open,
    ) -> Result<Program> {
        Gathered::one_open(entry, dependencies, open)?.infer(dependencies)
    }

    /// **A test program as `nikaia test` builds it**
    /// ([ADR-testing-v1](../../../docs/specification/adr/adr-testing-v1.md) D5, #972):
    /// the file alone, with the packages it depends on, and no ledger
    /// described beside it, as in the project of its own the test builds.
    pub fn read_program_test(entry: &Path, dependencies: &[Dependency]) -> Result<Program> {
        Self::read_program_test_open(entry, dependencies, &Open::new())
    }

    /// [`Program::read_program_test`] over [`Open`].
    pub fn read_program_test_open(
        entry: &Path,
        dependencies: &[Dependency],
        open: &Open,
    ) -> Result<Program> {
        Gathered::program_test_open(entry, dependencies, open)?.infer(dependencies)
    }

    /// **The program as `nikaia test` builds it**
    /// ([ADR-testing-v1](../../../docs/specification/adr/adr-testing-v1.md) D1): every
    /// `test` block of the program's own files is a function, and the entry's
    /// `main` is replaced by one that runs the test whose number it is given
    /// as its first argument - so the program is compiled once and each test
    /// runs in a process of its own. A package that is a dependency keeps no
    /// tests; nor does an entry with no test, which is then the program as
    /// every other build sees it.
    pub fn read_for_tests(
        entry: &Path,
        dependencies: &[Dependency],
        in_project: bool,
    ) -> Result<Program> {
        Self::read_for_tests_open(entry, dependencies, in_project, &Open::new())
    }

    /// **The `test` blocks [`Program::read_for_tests`] would run**, without
    /// inferring the ledger: `nikaia test` picks the tests it runs from
    /// these, and the build that runs them infers the program once.
    pub fn tests_of(
        entry: &Path,
        dependencies: &[Dependency],
        in_project: bool,
    ) -> Result<Vec<TestCase>> {
        Ok(Gathered::for_tests_open(entry, dependencies, in_project, &Open::new())?.tests)
    }

    /// [`Program::read_for_tests`] over [`Open`].
    pub fn read_for_tests_open(
        entry: &Path,
        dependencies: &[Dependency],
        in_project: bool,
        open: &Open,
    ) -> Result<Program> {
        Gathered::for_tests_open(entry, dependencies, in_project, open)?.infer(dependencies)
    }

    fn of(
        mut units: Vec<Unit>,
        dependencies: &[Dependency],
        foreign: &crate::project::Foreign,
    ) -> Result<Program> {
        let described = &foreign.descriptions;
        // **`std`'s ledger, with what `[package] described` names over it**
        // (#1976): the library the program's own files are inferred against.
        let mut library = crate::project::base_library(foreign);
        // **A package already lowered into a crate** (ADR-toolchain-package-reach-v1
        // D2): only its ledger is read, inferred as its own manifest says and
        // kept as `lower-std` keeps it; its files are its crate's.
        let mut elsewhere: Vec<(String, nikaia_compiler::ty::Ledger)> = Vec::new();
        for dependency in dependencies {
            let Some(lowered) = &dependency.lowered else {
                continue;
            };
            let (name, root) = (&dependency.name, &dependency.root);
            let ledger = crate::sysroot::lowered_elsewhere_ledger_at(name, root, lowered)
                .with_context(|| format!("the ledger of `{name}` ({})", root.display()))?;
            nikaia_compiler::ledger_ops::absorb_into(
                &mut library,
                Some(name),
                &Default::default(),
                &ledger,
            );
            elsewhere.push((name.clone(), ledger));
        }
        let over_std = !foreign.over_std.functions.is_empty() || !foreign.over_std.types.is_empty();
        // **A `test` block is compiled only by `nikaia test`** (ADR-testing-v1 D1),
        // which has turned every one it runs into a function by now: what is
        // left is left out, set aside for the walks, which read it as code that
        // may break a fact (ADR-prover-loops-v1 D18), so the program is proved
        // as `lower-std` and `nikaia test` prove it.
        for unit in &mut units {
            for parsed in std::iter::once(&mut unit.parsed).chain(unit.proved.as_mut()) {
                let program = &mut parsed.program;
                let (tests, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut program.items)
                    .into_iter()
                    .partition(|item| matches!(item.node, Item::Test { .. }));
                program.items = kept;
                program.set_aside.extend(tests);
            }
        }
        // **A type's rule is a fact only where no file of its package, and
        // no package using it, can break it** (ADR-contracts-v1 D20).
        for range in groups(&units) {
            let mut files: Vec<(&mut crate::parser::Parsed, &str)> = units[range.clone()]
                .iter_mut()
                .map(|u| (&mut u.parsed, u.source.as_str()))
                .collect();
            crate::type_rules::across_files(&mut files);
            drop(files);
            // The parses the walks prove read the same rules (D18).
            if units[range.clone()].iter().any(|u| u.proved.is_some()) {
                let mut files: Vec<(&mut crate::parser::Parsed, &str)> = units[range]
                    .iter_mut()
                    .map(|u| {
                        (
                            u.proved.as_mut().unwrap_or(&mut u.parsed),
                            u.source.as_str(),
                        )
                    })
                    .collect();
                crate::type_rules::across_files(&mut files);
            }
        }
        // **The dependencies first, and the program's own package last**
        // (ADR-100 D5): in Nikaia (`modules_program_of`, ADR-294, #125).
        let mut their_renames = BTreeMap::new();
        for dependency in dependencies.iter().rev() {
            their_renames.insert(dependency.name.clone(), dependency.renames.clone());
        }
        let host = ProgramHost {
            units: &units,
            library,
            spreads: RefCell::new(vec![parser::Spreads::new(); units.len()]),
            checked: RefCell::new(None),
        };
        let parts = collecting::modules_program_of(
            &host,
            &units.iter().map(|u| u.parsed.view()).collect::<Vec<_>>(),
            described,
            dependencies,
            &packages_of(&units),
            &units.iter().map(|u| u.renames.clone()).collect::<Vec<_>>(),
            &their_renames,
            over_std,
        );
        // **A spread whose width is known now is written out, and the program
        // is read as that** (ADR-call-spread-v1 D4): each round takes one
        // more level of spreads in spreads, and the last finds none.
        // A spread written out is not found again, so the rounds end.
        let spreads = host.spreads.into_inner();
        let news = |(unit, found): (&Unit, &parser::Spreads)| {
            found.keys().any(|at| !unit.spreads.contains_key(at))
        };
        if units.iter().zip(&spreads).any(news) {
            return Self::of(
                read_spread(units, spreads, dependencies)?,
                dependencies,
                foreign,
            );
        }
        // **An impl that keeps more than another package's trait column is
        // refused** (ADR-277 D17, `NK1264`): said in Nikaia.
        if let Some(refused) = parts.refused {
            return Err(crate::diagnostics::refuse(refused));
        }
        // The checked units are the join's pass only against `std` alone.
        let own_checked = parts
            .own_checked_from
            .and_then(|_| host.checked.into_inner());
        let mut contracts = parts.contracts;
        for (name, ledger) in &elsewhere {
            nikaia_compiler::ledger_ops::absorb_into(
                &mut contracts,
                Some(name),
                &Default::default(),
                &ledger,
            );
        }
        Ok(Program {
            units,
            entry_shown_as: None,
            described: std::sync::Arc::new(nikaia_compiler::ty::Ledger::blank()),
            contracts: std::sync::Arc::new(contracts),
            as_its_own: parts.as_its_own,
            lowered: parts
                .lowered
                .into_iter()
                .map(|(name, ledger)| (name, std::sync::Arc::new(ledger)))
                .collect(),
            elsewhere: elsewhere.into_iter().map(|(name, _)| name).collect(),
            beneath: dependencies
                .iter()
                .filter(|dependency| dependency.beneath)
                .map(|dependency| dependency.name.clone())
                .collect(),
            tests: Vec::new(),
            paused_by_code: parts.paused_by_code,
            pauses: parts.pauses,
            own_checked,
            checked_facts: BTreeMap::new(),
            raw_path_checks: BTreeMap::new(),
            keepers: parts.keepers,
        })
    }

    /// The ledger the files of `package` are lowered against.
    pub fn lowered_against(
        &self,
        package: Option<&String>,
    ) -> &std::sync::Arc<nikaia_compiler::ty::Ledger> {
        package
            .and_then(|name| self.lowered.get(name))
            .unwrap_or(&self.contracts)
    }

    /// Each unit's path as a message says it: the entry under
    /// [`Program::entry_shown_as`] where that is set.
    pub fn shown_paths(&self) -> Vec<String> {
        // In Nikaia (`tools/modules.nika`, ADR-294, #125).
        let paths: Vec<String> = self
            .units
            .iter()
            .map(|u| u.path.display().to_text())
            .collect();
        nikaia_compiler::modules::shown_paths(&paths, self.entry_shown_as.as_deref())
    }

    /// **[ADR-288](../../../docs/specification/adr/adr-288.md) D29's note**:
    /// the program's own `pub` functions that could promise more about pausing
    /// than they do (`tools/modules.nika`).
    pub fn could_promise(&self) -> String {
        nikaia_compiler::modules::could_promise(
            &self.contracts,
            &self.as_its_own,
            &self.paused_by_code,
        )
    }

    /// **[ADR-288](../../../docs/specification/adr/adr-288.md) D32's warning**
    /// for every `pub` function of the program's own that can pause now, which
    /// the committed ledger picks from (`tools/modules.nika`,
    /// `lost_sync_against`).
    pub fn lost_sync_all(&self) -> Vec<nikaia_compiler::modules::SyncLost> {
        nikaia_compiler::modules::lost_sync_all(
            &self.contracts,
            &self.as_its_own,
            &self.pauses,
            &mut |finding: &nikaia_compiler::check_state::CheckFinding, unit: i64| {
                let unit = &self.units[unit as usize];
                crate::diagnostics::render_finding(
                    finding,
                    &unit.path.display().to_text(),
                    &unit.source,
                )
            },
        )
    }

    /// **The program's contracts as its own files are checked against them**
    /// ([ADR-288](../../../docs/specification/adr/adr-288.md) D28), in
    /// `tools/modules.nika`. [`Program::contracts`] stays the ledger the
    /// lowering reads and the one written beside the program.
    pub fn contracts_as_promised(&self) -> nikaia_compiler::ty::Ledger {
        nikaia_compiler::modules::contracts_as_promised(&self.contracts, &self.as_its_own)
    }

    /// The **packages** this program reaches, by the name a `use` writes
    /// (`tools/modules.nika`).
    pub fn package_names(&self) -> std::collections::BTreeSet<String> {
        let mut names = nikaia_compiler::modules::package_names(&packages_of(&self.units));
        names.extend(self.elsewhere.iter().cloned());
        names
    }

    /// Whether this is one file, in which case nothing about the build changes.
    pub fn is_single_file(&self) -> bool {
        nikaia_compiler::modules::is_single_file(self.units.len() as i64)
    }

    /// Every source that took part, in the order they are emitted - which is
    /// what the cache key has to cover (Part III, 13.1: "the SHA256 of each
    /// `.nika` source that took part").
    pub fn sources(&self) -> Vec<&str> {
        self.units.iter().map(|u| u.source.as_str()).collect()
    }

    /// The whole package as one Rust file.
    ///
    /// **One crate root per package** (ADR-286 D1). One namespace in this
    /// language is one namespace in the language below, so the program's own
    /// files need no `mod`, no `use super::*` and nothing for a reader to
    /// resolve. `pub` becomes `pub`, which is what publishes a name out of the
    /// package - the same move ADR-017 D2 made with `html::Render`: put the rule
    /// where the language below can act on it rather than re-implementing it
    /// here.
    ///
    /// **A dependency is a `mod` at that root** (D2), named by the manifest key,
    /// so `http::serve()` in Nikaia is `http::serve()` in Rust and nothing
    /// resolved it (ADR-grammar-lowering-v1 D2). Each opens with `use super::*` under an
    /// `#[allow]`, which brings in the preamble the root wrote - the allow is
    /// because the import is **ours**, and a module that happens to use nothing
    /// from the preamble would otherwise produce a warning about a line no Nikaia
    /// source maps to (Part III, C.1).
    ///
    /// The program's own files go **first**, the entry first among them, because
    /// the entry is the file that may declare `main` and a reader opens the
    /// generated file at the top.
    pub fn emit(&self, build: crate::emit::Build) -> Result<crate::emit::Lowered> {
        self.emit_reading(build, &crate::assets::Reads::none())
    }

    /// The same, told what this build may read while it builds
    /// ([ADR-310](../../../docs/specification/adr/adr-310.md)).
    ///
    /// **A second entry point and not a field on `Build`**: `Build` is the
    /// machine and the switches, copied freely, and what a build may read is a
    /// fact about the invocation with a lifetime on it. A caller with nothing
    /// to say passes [`crate::assets::Reads::none`], which is D1.
    pub fn emit_reading(
        &self,
        build: crate::emit::Build,
        reads: &crate::assets::Reads,
    ) -> Result<crate::emit::Lowered> {
        // In Nikaia (`modules_emit_reading`, ADR-294, #125, #4160): the
        // trust decision, the header, the order the units are emitted in,
        // the entry, the refusal's line and where the source map lies.
        let host = EmitHost {
            program: self,
            build,
            reads,
            beside: self.units.iter().map(|unit| &unit.parsed).collect(),
            tables: OnceTables::of(self),
            errors: RefCell::new(BTreeMap::new()),
            failed: RefCell::new(None),
        };
        let emitted = collecting::modules_emit_reading(
            &host,
            &packages_of(&self.units),
            &self
                .units
                .iter()
                .map(|unit| unit.module.clone())
                .collect::<Vec<_>>(),
            &self.shown_paths(),
            &self.sources(),
        );
        let emitted = match emitted {
            Ok(emitted) => emitted,
            Err(error) => {
                return Err(host
                    .failed
                    .into_inner()
                    .unwrap_or_else(|| anyhow::anyhow!("{error}")));
            }
        };
        Ok(crate::emit::Lowered {
            rust: emitted.rust,
            map: crate::emit::SourceMap::from_parts(emitted.entries, emitted.checks),
            published: emitted.published,
            warned: Default::default(),
            warnings: emitted.warnings,
        })
    }
}

/// **What assembling a program's ledgers asks of the compiler** (M3b): each
/// unit handed through, the inference over a run of them, and the checked
/// units of the program's own group, kept here for [`Program`]. The choices
/// around them are Nikaia (`modules_program_of`, `modules_package_ledger`).
struct ProgramHost<'a> {
    units: &'a [Unit],
    /// `std`'s ledger, with what `[package] described` names over it (#1976).
    library: nikaia_compiler::ty::Ledger,
    /// The width of each spread that still stands in a unit's calls.
    spreads: RefCell<Vec<parser::Spreads>>,
    /// The checked units of the last own group.
    checked: RefCell<Option<Vec<crate::check::Checked>>>,
}

impl ModulesLedgerHost for ProgramHost<'_> {
    fn read_beside(&self, path: &Path) -> Option<nikaia_compiler::ty::Ledger> {
        crate::contracts::read_beside(path)
    }

    fn this_compiler(&self) -> nikaia_compiler::ty::Ledger {
        crate::ledger_columns::ledger_empty()
    }

    fn inferred(&self, entry: &Path) -> Option<nikaia_compiler::ty::Ledger> {
        inferred(entry)
    }
}

impl collecting::ModulesProgramHost<Parsed> for ProgramHost<'_> {
    fn empty_ledger(&self) -> nikaia_compiler::ty::Ledger {
        crate::ledger_columns::ledger_empty()
    }

    fn library(&self) -> &nikaia_compiler::ty::Ledger {
        &self.library
    }

    fn unit_parsed(&self, at: i64) -> &Parsed {
        &self.units[at as usize].parsed
    }

    fn unit_program(&self, at: i64) -> &crate::ast::Program {
        &self.units[at as usize].parsed.program
    }

    fn unit_words(&self, at: i64) -> &winnow_grammar::InternerContext {
        &self.units[at as usize].parsed.interner
    }

    fn unit_path(&self, at: i64) -> PathBuf {
        self.units[at as usize].path.clone()
    }

    fn unit_source(&self, at: i64) -> &str {
        &self.units[at as usize].source
    }

    fn unit_spread_left(&self, at: i64) -> bool {
        self.units[at as usize].parsed.spread_left
    }

    fn unit_is_copy(&self, at: i64) -> bool {
        self.units[at as usize].parsed.copied_from.is_some()
    }

    fn trust_table(&self) -> Vec<String> {
        crate::build_state::program_trust_table()
    }

    fn infer_group(
        &self,
        from: i64,
        to: i64,
        beside: &[i64],
        dependency: bool,
        library: &nikaia_compiler::ty::Ledger,
    ) -> collecting::ModulesInferred {
        let units = &self.units[from as usize..to as usize];
        let parsed: Vec<&Parsed> = units.iter().map(|u| &u.parsed).collect();
        let beside: Vec<&Parsed> = beside
            .iter()
            .map(|at| &self.units[*at as usize].parsed)
            .collect();
        let walked_as: Vec<Option<&Parsed>> = units.iter().map(|u| u.proved.as_ref()).collect();
        // Each question the ledger pass asks is placed in its file, where it
        // is asked first (the lowering's pass, #2684).
        let files = units
            .iter()
            .map(|u| (u.path.clone(), u.source.clone()))
            .collect();
        let infer = || {
            crate::proofs::with_units(files, || {
                crate::contracts::infer_package_beside(&parsed, &beside, &walked_as, library)
            })
        };
        // A dependency's ledger is inferred from its own `nikaia.proofs` and
        // kept out of this build's (ADR-270 D23).
        let (ledger, checked, noted) = if dependency {
            crate::proofs::for_package(&units[0].path, infer)
        } else {
            infer()
        };
        let callees = (0..units.len())
            .map(|at| {
                checked
                    .get(at)
                    .map_or_else(BTreeMap::new, |c| c.facts.method_callees.clone())
            })
            .collect();
        for (at, unit) in checked.iter().enumerate() {
            self.spreads.borrow_mut()[from as usize + at] = unit.facts.spreads.clone();
        }
        if !dependency {
            *self.checked.borrow_mut() = Some(checked);
        }
        collecting::ModulesInferred {
            ledger,
            callees,
            noted,
        }
    }

    fn render_finding(
        &self,
        at: i64,
        finding: &nikaia_compiler::check_state::CheckFinding,
    ) -> String {
        let unit = &self.units[at as usize];
        crate::diagnostics::render_finding(finding, &unit.path.display().to_text(), &unit.source)
    }

    fn unit_in_a_batch(&self, at: i64) -> Option<String> {
        let unit = &self.units[at as usize];
        let alone = crate::project::in_a_batch()
            && unit.parsed.copied_from.is_none()
            && unit.proved.is_none();
        alone.then(|| format!("{} {:?}", unit.parsed.spread_left, unit.spreads).into())
    }

    fn batch_ledger(&self, key: &str, from: i64) -> Option<nikaia_compiler::ty::Ledger> {
        let (ledger, spreads) = batch_ledgers().get(key).cloned()?;
        self.spreads.borrow_mut()[from as usize..][..spreads.len()].clone_from_slice(&spreads);
        Some(ledger)
    }

    fn batch_remember_ledger(
        &self,
        key: &str,
        from: i64,
        to: i64,
        ledger: &nikaia_compiler::ty::Ledger,
    ) {
        let spreads: Vec<parser::Spreads> = self.spreads.borrow()[from as usize..to as usize]
            .to_vec()
            .into();
        batch_ledgers().insert(key.to_text(), (ledger.clone(), spreads));
    }
}

/// What the batch remembers of a dependency: its ledger and the spreads its
/// inference found.
type BatchLedgers = BTreeMap<String, (nikaia_compiler::ty::Ledger, Vec<parser::Spreads>)>;

/// The batch's memo of its dependencies' ledgers (`modules_package_ledger`,
/// which builds the key).
fn batch_ledgers() -> std::sync::MutexGuard<'static, BatchLedgers> {
    static LEDGERS: std::sync::Mutex<BatchLedgers> = std::sync::Mutex::new(BTreeMap::new());
    LEDGERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// **What emitting a program asks of the compiler** (M3b): the emitter over
/// one unit or over several on every core, handed through
/// (ADR-platform-layer-v1 D2, #4160); the error of each unit that did not
/// lower, and the one `modules_emit_reading` names the program's.
struct EmitHost<'a> {
    program: &'a Program,
    build: crate::emit::Build,
    reads: &'a crate::assets::Reads,
    /// **Every file, for every file.** What a `comptime` came to is the
    /// checker's answer and the emitter writes it, so the two have to be
    /// asked the same question — a unit lowered against fewer files than it
    /// was checked against would refuse an item the check accepted.
    beside: Vec<&'a Parsed>,
    /// The tables of `beside`, made once: every unit is in it, so each
    /// unit's own are these.
    tables: OnceTables,
    errors: RefCell<BTreeMap<usize, anyhow::Error>>,
    failed: RefCell<Option<anyhow::Error>>,
}

/// The program's emitter tables (`crate::emit::PackageTables`), each made by
/// the first who asks: a unit on any core, or `barrier_names` for the seeds.
pub(crate) struct OnceTables {
    seeds: std::sync::OnceLock<crate::emit::seeds::Seeds>,
    sharing: std::sync::OnceLock<PackageSharing>,
    /// Those read off a ledger, for each ledger units are lowered against
    /// ([`Program::lowered_against`]): the program's under `None`.
    by_ledger: BTreeMap<Option<String>, LedgerTables>,
}

/// The tables read off one ledger.
#[derive(Default)]
struct LedgerTables {
    graphs: std::sync::OnceLock<nikaia_compiler::emit_contracts::EmitReachGraphs>,
    own_methods: std::sync::OnceLock<nikaia_compiler::ty::MethodIndex>,
    results: std::sync::OnceLock<nikaia_compiler::views::ResultPackage>,
}

/// **The `Shared` slots each package's files agree on** (ADR-037 D7, #5602),
/// by package, with the facts of the check walked for it.
#[derive(Default)]
pub(crate) struct PackageSharing {
    outside: BTreeMap<Option<String>, BTreeSet<String>>,
    /// Of the units the check left none for, so that the emitter walks no
    /// file twice.
    facts: BTreeMap<usize, nikaia_compiler::check_facts::CheckFacts>,
}

impl PackageSharing {
    /// `beside` is every unit of `program`, in its order.
    pub(crate) fn of(
        program: &Program,
        beside: &[&Parsed],
        reads: &crate::assets::Reads,
        tables: &OnceTables,
        crossings_are_possible: bool,
    ) -> Self {
        let mut made = Self::default();
        if !nikaia_compiler::sharing::a_slot_can_be_shared(&program.contracts) {
            return made;
        }
        let mut packages: BTreeMap<Option<String>, Vec<usize>> = BTreeMap::new();
        for (at, unit) in program.units.iter().enumerate() {
            packages.entry(unit.package.clone()).or_default().push(at);
        }
        packages.retain(|_, files| files.len() > 1);
        let mut keeps = BTreeMap::new();
        for at in packages.values().flatten() {
            let package = program.units[*at].package.as_ref();
            let own = program.lowered_against(package);
            let own_methods = tables.own_methods(program, package);
            let keeps = keeps
                .entry(package.filter(|name| program.lowered.contains_key(*name)))
                .or_insert_with(|| crate::ledger_columns::keep_beside(beside, own, std_ledger()));
            if program
                .checked_facts
                .get(at)
                .is_some_and(|facts| facts.keep_plans.is_some())
            {
                continue;
            }
            let mut facts = program.checked_facts.get(at).cloned().unwrap_or_else(|| {
                crate::check::propagation_against_indexed(
                    beside[*at],
                    beside,
                    own,
                    &program.described,
                    reads,
                    own_methods,
                    true,
                )
            });
            facts.keep_plans = Some(crate::ledger_columns::keep_buffer_plans_indexed(
                beside[*at],
                Some(&*keeps),
                own,
                std_ledger(),
                own_methods,
                crate::emit::std_methods(),
            ));
            made.facts.insert(*at, facts);
        }
        for (package, files) in packages {
            let units: Vec<&Parsed> = files.iter().map(|at| beside[*at]).collect();
            let facts: Vec<&nikaia_compiler::check_facts::CheckFacts> = files
                .iter()
                .filter_map(|at| made.facts.get(at).or_else(|| program.checked_facts.get(at)))
                .collect();
            let outside = crate::ledger_columns::sharing_outside_of(
                &units,
                program.lowered_against(package.as_ref()),
                std_ledger(),
                crossings_are_possible,
                &facts,
            );
            made.outside.insert(package, outside);
        }
        made
    }

    /// What the files of `package` agree on.
    pub(crate) fn outside(&self, package: &Option<String>) -> Option<&BTreeSet<String>> {
        self.outside.get(package)
    }
}

impl OnceTables {
    pub(crate) fn of(program: &Program) -> OnceTables {
        OnceTables {
            seeds: Default::default(),
            sharing: Default::default(),
            by_ledger: std::iter::once(None)
                .chain(program.lowered.keys().cloned().map(Some))
                .map(|name| (name, LedgerTables::default()))
                .collect(),
        }
    }

    /// The tables of the ledger the files of `package` are lowered against.
    fn of_ledger(&self, package: Option<&String>) -> &LedgerTables {
        self.by_ledger
            .get(&package.cloned())
            .unwrap_or_else(|| &self.by_ledger[&None])
    }

    fn own_methods(
        &self,
        program: &Program,
        package: Option<&String>,
    ) -> &nikaia_compiler::ty::MethodIndex {
        self.of_ledger(package)
            .own_methods
            .get_or_init(|| nikaia_compiler::ty::method_index(program.lowered_against(package)))
    }

    fn seeds(&self, beside: &[&Parsed], program: &Program) -> &crate::emit::seeds::Seeds {
        self.seeds
            .get_or_init(|| crate::emit::seeds_of(beside, &program.described))
    }

    /// What unit `at` is emitted with.
    fn all(
        &self,
        beside: &[&Parsed],
        program: &Program,
        build: &crate::emit::Build,
        reads: &crate::assets::Reads,
        at: usize,
    ) -> crate::emit::PackageTables<'_> {
        let unit = &program.units[at];
        let package = unit.package.as_ref();
        let own = program.lowered_against(package);
        let tables = self.of_ledger(package);
        let own_methods = self.own_methods(program, package);
        // A package's own first file, for what its results hand back.
        let first = match unit.inside {
            true => program.units.iter().position(|u| u.package == unit.package),
            false => Some(0),
        };
        let sharing = self.sharing.get_or_init(|| {
            PackageSharing::of(program, beside, reads, self, build.crossings_are_possible())
        });
        crate::emit::PackageTables {
            graphs: Some(tables.graphs.get_or_init(|| {
                let views: Vec<_> = beside.iter().map(|file| file.view()).collect();
                nikaia_compiler::emit_contracts::emit_contracts_package_graphs(
                    &views,
                    own,
                    package.filter(|_| unit.inside).map(|name| &**name),
                )
            })),
            seeds: Some(self.seeds(beside, program)),
            own_methods: Some(own_methods),
            results: first.and_then(|at| beside.get(at)).map(|first| {
                tables
                    .results
                    .get_or_init(|| crate::views::result_package(first, own, std_ledger()))
            }),
            sharing: sharing.outside(&unit.package),
        }
    }
}

impl EmitHost<'_> {
    /// What the units `of` picks need of the file they are written into.
    fn needs(&self, of: impl Fn(&Unit) -> bool) -> crate::emit::Needs {
        self.program.units.iter().filter(|unit| of(unit)).fold(
            crate::emit::Needs::none(),
            |acc, u| {
                acc.join(&crate::proofs::for_unit(
                    &u.path,
                    &u.source,
                    u.foreign(),
                    || crate::emit::needs_of(&u.parsed),
                ))
            },
        )
    }

    /// The files this crate is written from: the program's own and its
    /// directories'.
    fn here(&self) -> Vec<&Parsed> {
        self.program
            .units
            .iter()
            .filter(|unit| !unit.foreign())
            .map(|unit| &unit.parsed)
            .collect()
    }

    fn own(&self) -> Vec<&Parsed> {
        self.program
            .units
            .iter()
            .filter(|u| u.package.is_none())
            .map(|u| &u.parsed)
            .collect()
    }

    /// The program's own files, for the questions asked in them.
    fn own_files(&self) -> Vec<(PathBuf, String)> {
        self.program
            .units
            .iter()
            .filter(|u| u.package.is_none())
            .map(|u| (u.path.clone(), u.source.clone()))
            .collect()
    }

    /// The body handed to Nikaia: the error kept here, its refusal's byte
    /// and message (`diagnostics::refusal_at`) or its text handed on.
    fn handed(
        &self,
        at: usize,
        body: Result<crate::emit::Lowered>,
    ) -> collecting::ModulesUnitEmitted {
        let mut emitted = collecting::ModulesUnitEmitted {
            rust: String::new(),
            entries: Default::default(),
            checks: Default::default(),
            published: BTreeMap::new(),
            refused_at: None,
            error: None,
            warned: Default::default(),
        };
        match body {
            Ok(body) => {
                let (entries, checks) = body.map.into_parts();
                emitted.rust = body.rust;
                emitted.entries = entries;
                emitted.checks = checks;
                emitted.published = body.published;
                emitted.warned = body.warned;
            }
            Err(error) => {
                let said = format!("{error:#}");
                let refusal = crate::diagnostics::refusal_at(&error);
                emitted.refused_at = refusal.as_ref().map(|(byte, _)| *byte as i64);
                emitted.error = Some(refusal.map_or(said, |(_, message)| message));
                self.errors.borrow_mut().insert(at, error);
            }
        }
        emitted
    }
}

/// The body of unit `at` as the emitter writes it, in its file, the
/// generated `fn main` written from it where it is the `entry`.
#[allow(clippy::too_many_arguments)]
fn unit_body(
    program: &Program,
    beside: &[&Parsed],
    tables: &OnceTables,
    mut build: crate::emit::Build,
    reads: &crate::assets::Reads,
    provenance: nikaia_compiler::ty::Provenance,
    at: usize,
    entry: bool,
) -> Result<crate::emit::Lowered> {
    let unit = &program.units[at];
    // **A directory's items lie in its `mod`** (ADR-286 D38), private ones
    // `pub` for the project's tests and the copies its other packages hold;
    // that nobody else names one is the checker's to say.
    if unit.inside {
        let root = collecting::modules_directory_root(build.crate_root, &unit.module);
        build.crate_root = crate::project::kept_root(&root);
        build.every_item_public = true;
        build.in_directory = true;
    }
    crate::proofs::for_unit(&unit.path, &unit.source, false, || {
        let package = tables.all(beside, program, &build, reads, at);
        let walked = tables.sharing.get().and_then(|made| made.facts.get(&at));
        crate::emit::emit_module_body_at(
            &unit.parsed,
            beside,
            build,
            provenance,
            program.lowered_against(unit.package.as_ref()),
            &program.described,
            entry,
            reads,
            walked.or_else(|| program.checked_facts.get(&at)).cloned(),
            program
                .raw_path_checks
                .get(&at)
                .cloned()
                .unwrap_or_default(),
            package,
        )
    })
}

impl collecting::ModulesEmitHost for EmitHost<'_> {
    fn trust_checked(&self) -> nikaia_compiler::ty::Provenance {
        let checked = self.program.own_checked.as_ref().expect("checked units");
        crate::proofs::with_units(self.own_files(), || {
            crate::trust::trust_analyse_package_checked(&self.own(), std_ledger(), checked)
        })
        .provenance
    }

    fn trust_unchecked(&self) -> nikaia_compiler::ty::Provenance {
        crate::proofs::with_units(self.own_files(), || {
            crate::trust::trust_analyse_package(&self.own(), std_ledger())
        })
        .provenance
    }

    fn has_own_checked(&self) -> bool {
        self.program.own_checked.is_some()
    }

    fn is_collecting(&self) -> bool {
        crate::diagnostics::is_collecting()
    }

    fn unit_items(&self, at: i64) -> i64 {
        self.program.units[at as usize].parsed.program.items.len() as i64
    }

    fn keyed_functions(&self, package: &str) -> Vec<String> {
        let files: Vec<&Parsed> = self
            .program
            .units
            .iter()
            .filter(|u| u.package.as_deref() == Some(package))
            .map(|u| &u.parsed)
            .collect();
        crate::ledger_columns::maps_keyed_functions(&files, &self.program.contracts, package)
    }

    fn own_names(&self) -> BTreeSet<String> {
        names_in(&self.here())
    }

    fn barrier_names(&self, all: bool) -> BTreeSet<String> {
        match all {
            true => self
                .tables
                .seeds(&self.beside, self.program)
                .barrier_names(),
            false => crate::emit::barrier_names(&self.here(), &self.program.described),
        }
    }

    fn package_preamble(&self, package: &str) -> String {
        self.needs(|unit| unit.package.as_deref() == Some(package))
            .preamble(false, self.build.kani)
    }

    fn crate_root(&self) -> String {
        self.build.crate_root.to_text()
    }

    fn preamble(&self) -> String {
        let needs = self.needs(|unit| !unit.inside);
        // A package spliced under a hand-written root is no crate root (#2714).
        needs.preamble(self.build.crate_root == "crate", self.build.kani)
    }

    fn emit_unit(
        &self,
        at: i64,
        provenance: &nikaia_compiler::ty::Provenance,
        entry: bool,
    ) -> collecting::ModulesUnitEmitted {
        let at = at as usize;
        let body = unit_body(
            self.program,
            &self.beside,
            &self.tables,
            self.build,
            self.reads,
            *provenance,
            at,
            entry,
        );
        self.handed(at, body)
    }

    fn emit_all(
        &self,
        units: &[(i64, bool)],
        provenance: &nikaia_compiler::ty::Provenance,
    ) -> Vec<collecting::ModulesUnitEmitted> {
        // Started in the order given, answered in it (`in_parallel` answers
        // by index).
        let order: Vec<usize> = (0..units.len()).collect();
        let (program, beside, tables) = (self.program, &self.beside, &self.tables);
        let (build, reads) = (self.build, self.reads);
        let done = crate::proofs::in_parallel_deep(&order, None, true, |k| {
            let (at, entry) = units[k];
            unit_body(
                program,
                beside,
                tables,
                build,
                reads,
                *provenance,
                at as usize,
                entry,
            )
        });
        units
            .iter()
            .zip(done)
            .map(|((at, _), body)| self.handed(*at as usize, body))
            .collect()
    }

    fn render_refusal(&self, message: &str, at: i64, path: &str, source: &str) -> String {
        crate::diagnostics::render_refusal(message, at as usize, path, source)
    }

    fn render_warning(&self, message: &str, at: i64, path: &str, source: &str) -> String {
        crate::diagnostics::render_warning(message, at as usize, path, source)
    }

    fn fail(&self, at: i64, rendered: Option<&str>) {
        let error = self.errors.borrow_mut().remove(&(at as usize));
        *self.failed.borrow_mut() = match rendered {
            Some(rendered) => Some(crate::diagnostics::refuse(rendered.to_text())),
            None => error,
        };
    }

    fn has_main(&self) -> bool {
        let entry = &self.program.units[0].parsed;
        entry.program.items.iter().any(|item| {
            matches!(&item.node, crate::ast::Item::Fn { name: Some(name), .. }
                if entry.text(*name) == "main")
        })
    }
}

/// **Every `test` block of the program's own files, as a function**, and the
/// entry's `main` replaced by the one that runs them by number
/// ([ADR-testing-v1](../../../docs/specification/adr/adr-testing-v1.md) D1).
///
/// The dispatcher is Nikaia, appended to the entry's text and parsed with it,
/// so it goes through every check and the one lowering a program does: a test
/// body may pause and may fail, and `main` is where both are already answered
/// (ADR-303 D4). A test's function `throws`, so a failure that leaves its body
/// leaves `main` - which prints it and ends the process unsuccessfully.
fn with_tests_as_functions(mut units: Vec<Unit>) -> Result<(Vec<Unit>, Vec<TestCase>)> {
    use nikaia_compiler::modules;
    let own: Vec<usize> = (0..units.len())
        .filter(|&at| !units[at].foreign())
        .collect();
    // The package of each test, in their order.
    let packages: Vec<Option<String>> = own
        .iter()
        .flat_map(|&at| {
            let count = modules::modules_test_count(&units[at].parsed.program.items);
            std::iter::repeat_n(units[at].package.clone(), count as usize)
        })
        .collect();
    if packages.is_empty() || units.is_empty() || units[0].package.is_some() {
        return Ok((units, Vec::new()));
    }

    // **Each file with tests parsed again for them** (ADR-prover-loops-v1
    // D18): the parse the build proves stays beside, with its `test` blocks,
    // and the walks prove it rather than the functions made of them.
    let mut beside_all = BTreeMap::new();
    for &at in &own {
        let package = &units[at].package;
        beside_all.entry(package.clone()).or_insert_with(|| {
            let read: Vec<&Parsed> = units
                .iter()
                .filter(|unit| unit.package == *package)
                .map(|unit| &unit.parsed)
                .collect();
            crate::text_tiers::beside_fields(&read, beneath_of(&units, package.as_ref()))
        });
    }
    for &at in &own[1..] {
        if modules::modules_test_count(&units[at].parsed.program.items) == 0 {
            continue;
        }
        let mut again = parser::parse_spread(&units[at].source, &units[at].spreads)
            .with_context(|| format!("{} with its tests", units[at].path.display()))?;
        worded(&mut again, &units[at].paths);
        parser::complete_again(&mut again, &units[at].parsed)
            .with_context(|| format!("{} with its tests", units[at].path.display()))?;
        placed_again(&mut again, &units[at].parsed);
        again.package = units[at].parsed.package.clone();
        again.package_root = units[at].parsed.package_root.clone();
        crate::text_tiers::refine_with(&mut again, &beside_all[&units[at].package]);
        let proved = std::mem::replace(&mut units[at].parsed, again);
        units[at].proved = Some(proved);
    }

    // The entry first, because it is parsed again with the dispatcher in it.
    let entry = &units[0];
    let mut text = entry.source.clone();
    text.push('\n');
    // The dispatcher's own text is Nikaia's (`tools/modules.nika`).
    text.push_str(&modules::test_dispatcher(
        &entry.parsed.interner,
        &entry.parsed.program.items,
        &packages,
        DISPATCH,
    ));
    let mut parsed = parser::parse_spread(&text, &entry.spreads)
        .with_context(|| format!("{} with its tests", entry.path.display()))?;
    worded(&mut parsed, &entry.paths);
    parser::complete_again(&mut parsed, &entry.parsed)
        .with_context(|| format!("{} with its tests", entry.path.display()))?;
    placed_again(&mut parsed, &entry.parsed);
    // Against the published fields of the program's own files, as the entry
    // was without its tests (ADR-text-representation-v2 D17, #956).
    {
        let mut read: Vec<&Parsed> = units[1..]
            .iter()
            .filter(|unit| unit.package.is_none())
            .map(|unit| &unit.parsed)
            .collect();
        read.push(&parsed);
        let beside = crate::text_tiers::beside_fields(&read, beneath_of(&units, None));
        drop(read);
        crate::text_tiers::refine_with(&mut parsed, &beside);
    }
    let interner = &parsed.interner;
    modules::modules_dispatcher_as_main(
        &mut parsed.program.items,
        interner,
        DISPATCH,
        &mut |text| interner.intern_string(text),
    );
    let proved = std::mem::replace(&mut units[0].parsed, parsed);
    units[0].proved = Some(proved);

    let mut tests = Vec::new();
    for at in own {
        let unit = &mut units[at];
        let interner = &unit.parsed.interner;
        let found = modules::modules_tests_as_functions(
            &mut unit.parsed.program.items,
            &unit.source,
            tests.len() as i64,
            // The dispatcher in the entry calls it.
            unit.package.is_some(),
            &mut |text| interner.intern_string(text),
        );
        for (title, line) in found {
            tests.push(TestCase {
                title,
                path: unit.path.clone(),
                line: line as usize,
                number: tests.len(),
            });
        }
    }
    Ok((units, tests))
}

fn std_ledger() -> &'static nikaia_compiler::ty::Ledger {
    crate::build_state::std_ledger()
}

/// Every name an expression of these files writes (`modules_names_in`,
/// `tools/modules.nika`).
fn names_in(files: &[&crate::parser::Parsed]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for parsed in files {
        nikaia_compiler::modules::modules_names_in(
            &parsed.interner,
            &parsed.program.items,
            &mut names,
        );
    }
    names
}

/// What the project around `entry` is at its boundary: the descriptions of
/// the crates it declares (`contracts/<crate>.contracts`) and what its
/// manifest says of `std` (#1976), or none outside a project
/// (`modules_project_root`).
fn foreign_beside(entry: &Path) -> crate::project::Foreign {
    collecting::modules_project_root(entry)
        .map(|root| crate::project::foreign_of(&root))
        .unwrap_or_else(no_foreign)
}

/// A program with no project around it.
fn no_foreign() -> crate::project::Foreign {
    nikaia_compiler::project_members::project_members_no_foreign()
}
