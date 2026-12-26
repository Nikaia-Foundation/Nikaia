//! **A `comptime` that calls a function is compiled and run**
//! ([ADR-321](../../../docs/specification/adr/adr-321.md) D1).
//!
//! The initialiser and everything it calls are lowered as the program is,
//! compiled for the machine that builds and run there; what the program prints
//! is the value. One implementation of the language computes the build-time
//! and the run-time answer, so an overflow stops the build where it would stop
//! the program, and a function of `std`'s Rust half runs as it does when the
//! program runs.
//!
//! **What is built here** (#468's first stage): one small program per
//! `comptime`, against `std` alone. It is linked against one dynamic library
//! that names `std` (D3, the *bundle*), compiled by `rustc` directly and run
//! once; its answer is kept under a key of the code that produced it (D4), so
//! an unchanged `comptime` is neither compiled nor run again - which is also
//! what keeps a lowering inside Cargo's own build from starting another.
//!
//! The program is the file's items without its `fn main` and without its
//! `comptime`s, then the `comptime`s already worked out, each as the literal it
//! came to, and a function that hands back the initialiser. Its `main` writes
//! the value in the encoding a grammar run already uses
//! ([`crate::grammar_run::decode`]).

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::ast::Expr;
use crate::grammar_run::Wall;
use crate::parser::Parsed;
use nikaia_compiler::build_values::BuildValue as Value;
use nikaia_compiler::ty::Ty;

use nikaia_compiler::comptime_tree as tree;
/// The name the sub-program hands the value back under. **The sub-program's
/// tree work is Nikaia's** (`tools/comptime_tree.nika`, K1 and K2); what
/// stays here holds the `Parsed` files and hands their items over.
pub(crate) use nikaia_compiler::comptime_tree::VALUE_FN;

/// **The sub-program for one initialiser** (`comptime_sub_program`), or
/// nothing where this stage does not build one: a type with no written form,
/// or an earlier `comptime` whose value is not a literal.
pub(crate) fn sub_program(
    parsed: &Parsed,
    bound: &str,
    value: &Expr,
    ty: &Ty,
    known: &mut dyn FnMut(&str) -> Option<Value>,
    typed: &mut dyn FnMut(&str) -> Option<Ty>,
) -> Option<Parsed> {
    let mut kept = parsed.keeping(|item| tree::comptime_keeps(item, &parsed.interner));
    let interner = &kept.interner;
    let built = tree::comptime_sub_program(
        &mut kept.program.items,
        &parsed.program.items,
        &parsed.interner,
        bound,
        value,
        ty,
        &mut &mut *known,
        &mut &mut *typed,
        &mut |text: &str| interner.intern_string(text),
    );
    built.then_some(kept)
}

/// **One file of the program as the sub-program carries it**
/// (`comptime_unit_without_its_constants`), or nothing where a constant that
/// was worked out has no literal here.
pub(crate) fn unit_without_its_constants(
    parsed: &Parsed,
    bound: &str,
    known: &mut dyn FnMut(&str) -> Option<Value>,
    typed: &mut dyn FnMut(&str) -> Option<Ty>,
) -> Option<Parsed> {
    let mut kept = parsed.keeping(|item| tree::comptime_keeps(item, &parsed.interner));
    let interner = &kept.interner;
    let carried = tree::comptime_unit_without_its_constants(
        &mut kept.program.items,
        &parsed.program.items,
        &parsed.interner,
        bound,
        &mut &mut *known,
        &mut &mut *typed,
        &mut |text: &str| interner.intern_string(text),
    );
    carried.then_some(kept)
}

/// **Without what reads a constant the sub-program does not hold** (#528,
/// #529; `comptime_readers_dropped`, followed through over the files). What
/// went is handed back.
pub(crate) fn without_readers(units: &mut [Parsed], absent: BTreeSet<String>) -> BTreeSet<String> {
    // **The count is read before the cell is lent**: a `borrow()` in the
    // argument list lives to the end of the call, and the closure's
    // `borrow_mut()` then panics.
    let count = units.len() as i64;
    let units = RefCell::new(units);
    tree::comptime_readers_dropped(count, absent, &mut |at: i64, gone: &BTreeSet<String>| {
        drop_readers(&mut units.borrow_mut()[at as usize], gone)
    })
}

/// `unit` without what reads a name of `gone` (`comptime_drop_readers`).
fn drop_readers(unit: &mut Parsed, gone: &BTreeSet<String>) -> Vec<String> {
    tree::comptime_drop_readers(&mut unit.program.items, &unit.interner, gone)
}

/// Every `comptime` the files declare, by name.
pub(crate) fn constants_of<'a>(files: impl IntoIterator<Item = &'a Parsed>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for parsed in files {
        tree::comptime_constants_of(&parsed.program.items, &parsed.interner, &mut out);
    }
    out
}

/// **The units of a build-time program, as `ComptimeLowerHost` answers
/// about them** (`tools/comptime_tree.nika`, K3a): the files, the emitter,
/// the build's trust and the source map stay here; Nikaia names the units by
/// index and assembles the text.
struct LowerHost<'a> {
    units: &'a [&'a Parsed],
    build: crate::emit::Build,
    provenance: crate::contracts::Provenance,
    map: RefCell<crate::emit::SourceMap>,
    /// What the emitter said where it refused a unit (#2294), the unit by
    /// its place among `units`.
    refused: RefCell<Option<tree::ComptimeRefusal>>,
}

impl<'a> LowerHost<'a> {
    fn new(
        units: &'a [&'a Parsed],
        build: crate::emit::Build,
        provenance: crate::contracts::Provenance,
    ) -> Self {
        LowerHost {
            units,
            build,
            provenance,
            map: RefCell::new(crate::emit::SourceMap::default()),
            refused: RefCell::new(None),
        }
    }

    fn those(&self, at: &[i64]) -> Vec<&'a Parsed> {
        at.iter().map(|&at| self.units[at as usize]).collect()
    }
}

impl tree::ComptimeLowerHost for LowerHost<'_> {
    fn unit_count(&self) -> i64 {
        self.units.len() as i64
    }

    fn package_of(&self, at: i64) -> Option<String> {
        self.units[at as usize].package.clone()
    }

    fn preamble(&self) -> String {
        let needs = self
            .units
            .iter()
            .fold(crate::emit::Needs::none(), |acc, unit| {
                acc.join(&crate::emit::needs_of(unit))
            });
        // The program is its crate's root (#2714).
        needs.preamble(true, false)
    }

    fn emit_unit(
        &self,
        at: i64,
        beside: &[i64],
        contracts: &crate::contracts::Ledger,
        entry: bool,
        placed_at: Option<i64>,
    ) -> Option<String> {
        let unit = &without_foreign(self.units[at as usize], contracts);
        // A library's copied function reaches what the library does there
        // (ADR-specialization-1 D9), as the package itself is lowered for it.
        // And a dependency's module writes its private items `pub`: a private
        // `@stream` grammar's item type is named by the public trait its
        // parser implements, which rustc refuses inside a module (E0446).
        let mut build = self.build;
        build.every_item_public |=
            unit.package.is_some() || self.units.iter().any(|unit| unit.copied_from.is_some());
        let body = crate::emit::emit_module_body_at(
            unit,
            &self.those(beside),
            build,
            self.provenance,
            &std::sync::Arc::new(contracts.clone()),
            &std::sync::Arc::new(crate::contracts::Ledger::blank()),
            entry,
            // The run's own sub-program computes nothing itself (#2153).
            &crate::assets::Reads::none().building_nowhere(),
            None,
            BTreeMap::new(),
            crate::emit::PackageTables::default(),
        )
        .map_err(|error| *self.refused.borrow_mut() = Some(refusal_of(&error, at)))
        .ok()?;
        if let Some(placed_at) = placed_at {
            self.map
                .borrow_mut()
                .extend(body.map.placed(placed_at as usize, at as usize));
        }
        Some(body.rust)
    }

    fn infer_package(&self, at: &[i64]) -> crate::contracts::Ledger {
        use crate::contracts::LedgerOps;
        crate::contracts::Ledger::infer_package(&self.those(at), crate::contracts::std_ledger())
    }
}

/// **A program of several files, lowered as one** (Part I 9.1,
/// `comptime_lowered_units`): `entry` is the file that holds the value
/// function and so the `fn main`.
pub(crate) fn lowered_units(
    units: &[&Parsed],
    entry: usize,
    build: crate::emit::Build,
    contracts: &crate::contracts::Ledger,
    packages: &BTreeMap<String, crate::contracts::Ledger>,
    library: &crate::contracts::Ledger,
    // The checked units of the ledger's pass over the entry's package
    // against `library`, where the caller ran it (#2150).
    checked: Option<&[crate::check::Checked]>,
) -> Result<crate::emit::Lowered, Option<tree::ComptimeRefusal>> {
    let home = &units[entry].package;
    let beside: Vec<&Parsed> = units
        .iter()
        .copied()
        .filter(|u| &u.package == home)
        .collect();
    let provenance = match checked {
        Some(checked) => {
            crate::contracts::trust::analyse_package_checked(&beside, library, checked).provenance
        }
        None => crate::contracts::trust::analyse_package(&beside, library).provenance,
    };
    let host = LowerHost::new(units, build, provenance);
    // **The program's units are lowered knowing the packages they call**
    // (#5013), as the program itself is: a call that leaves out a
    // dependency's option writes the default its entry holds.
    let contracts = &with_packages(contracts, &with_the_traits_of(packages, units));
    let Some(rust) = tree::comptime_lowered_units(&host, entry as i64, contracts, packages) else {
        return Err(host.refused.into_inner());
    };
    Ok(crate::emit::Lowered {
        rust,
        map: host.map.into_inner(),
        published: Default::default(),
    })
}

/// `packages`, each with the traits `units` still declare: what the value does
/// not reach was left out of them (#3715), and a program imports each trait
/// its ledger names.
fn with_the_traits_of(
    packages: &BTreeMap<String, crate::contracts::Ledger>,
    units: &[&Parsed],
) -> BTreeMap<String, crate::contracts::Ledger> {
    let mut packages = packages.clone();
    for (package, ledger) in &mut packages {
        let declared: BTreeSet<&str> = units
            .iter()
            .filter(|unit| unit.package.as_ref() == Some(package))
            .flat_map(|unit| {
                unit.program
                    .items
                    .iter()
                    .filter_map(|item| match &item.node {
                        crate::ast::Item::Trait { name, .. } => Some(unit.text(*name)),
                        _ => None,
                    })
            })
            .collect();
        ledger
            .traits
            .retain(|name, _| declared.contains(name.as_str()));
    }
    packages
}

/// `ledger`, and each of `packages` under its name.
pub(crate) fn with_packages(
    ledger: &crate::contracts::Ledger,
    packages: &BTreeMap<String, crate::contracts::Ledger>,
) -> crate::contracts::Ledger {
    use crate::contracts::LedgerOps;
    let mut whole = ledger.clone();
    for (name, package) in packages {
        whole.absorb(Some(name), package.clone());
    }
    whole
}

/// **A file without its foreign parts** (ADR-321 D14,
/// `comptime_without_foreign`): what `ledger` says may not run while the
/// program is built (`bt_may_not_run`) goes.
pub(crate) fn without_foreign(parsed: &Parsed, ledger: &crate::contracts::Ledger) -> Parsed {
    let runs = |key: &str| {
        ledger
            .functions
            .get(key)
            .is_none_or(|contract| nikaia_compiler::build_eval::bt_may_not_run(contract).is_none())
    };
    let mut kept = parsed.keeping(|_| true);
    tree::comptime_without_foreign(&mut kept.program.items, &parsed.interner, &mut &runs);
    kept
}

/// **Each dependency, as the module the program names it by** (ADR-321 D13,
/// `comptime_dependency_modules`).
pub(crate) fn dependency_modules(
    units: &[&Parsed],
    packages: &BTreeMap<String, crate::contracts::Ledger>,
    build: crate::emit::Build,
    provenance: crate::contracts::Provenance,
) -> Option<String> {
    tree::comptime_dependency_modules(&LowerHost::new(units, build, provenance), packages)
}

/// **Each dependency's units, derived as the package they are** (ADR-321
/// D13, `comptime_by_package`), by the name the program reaches it by.
pub(crate) fn by_package(units: &[&Parsed]) -> BTreeMap<String, crate::contracts::Ledger> {
    let host = LowerHost::new(
        units,
        crate::emit::Build::default(),
        crate::contracts::Provenance::Trusted,
    );
    tree::comptime_by_package(&host)
}

/// **What a compiled build-time run came to**: the checker's own
/// `CheckComputed` (`tools/check_host.nika`).
pub(crate) use nikaia_compiler::check_host::CheckComputed as Computed;

/// A default's type as its run builds it: Nikaia's
/// (`tools/comptime_tree.nika`).
pub(crate) use nikaia_compiler::comptime_tree::comptime_as_built as as_built;

/// **Compile and run an initialiser** (ADR-321 D1): `value`, standing in
/// `files[here]`, of type `ty`, with every file of the program around it and
/// `known` for what earlier `comptime`s came to. The rule is asked first
/// (D2), of the ledger entry derived for the function that hands the value
/// back: every call it reaches, by name or on a value.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute(
    files: &[&Parsed],
    here: usize,
    bound: &str,
    value: &Expr,
    ty: &Ty,
    known: &dyn Fn(&str) -> Option<Value>,
    typed: &dyn Fn(&str) -> Option<Ty>,
    library: &crate::contracts::Ledger,
    build_time_dir: &crate::grammar_run::BuildTimeDir,
    bounds: Bounds,
    outer: &crate::contracts::Ledger,
    keys: &ProgramKeys,
) -> Computed {
    // **The sub-program's own inference and lowering compute no default
    // again**: they read the same functions, and a default compiled while a
    // default is compiled is the same question asked without end. Where the
    // program's ledger is at hand, they read what it recorded (#468).
    // **Their proofs are their own** (#3861): the value is computed only
    // where the user cache does not hold it, so the questions its walk
    // asks are kept in no book (`proofs::apart`), or the build's
    // `nikaia.proofs` would depend on that cache.
    let recorded = recorded_defaults(outer, library, files[here], files);
    crate::proofs::apart(|| {
        defaults_known_from(recorded, || {
            defaults_compiled_in(None, || {
                let host = ComputeHost {
                    files,
                    units: RefCell::new(Vec::new()),
                    library,
                    build_time_dir,
                    bounds,
                    keys,
                    derived_checked: RefCell::new(None),
                    refused: RefCell::new(None),
                };
                block_on(tree::comptime_value_computed(
                    &host,
                    here as i64,
                    bound,
                    value,
                    ty,
                    &mut &known,
                    &mut &typed,
                ))
            })
        })
    })
}

/// **What computing a build-time constant asks of the compiler**
/// (`ComptimeComputeHost`, K3a): the program's files, the units made from
/// them, the inference, the emitter and the build-time directory stay here; Nikaia names
/// files by their place and units by their index in `units`.
/// **The program's files as their two digests** (#4211), worked out at the
/// first question and shared by every value computed over the same files: a
/// file's check computes each of its `comptime`s with the same program, and
/// printing it whole once per value cost a second each.
#[derive(Default)]
pub(crate) struct ProgramKeys {
    /// The program's files as one number.
    program: std::cell::OnceCell<u64>,
    /// The program's files as their digest on disk, read from the names and
    /// not the interner's numbers.
    sources: std::cell::OnceCell<String>,
}

struct ComputeHost<'a> {
    files: &'a [&'a Parsed],
    units: RefCell<Vec<Parsed>>,
    library: &'a crate::contracts::Ledger,
    build_time_dir: &'a crate::grammar_run::BuildTimeDir,
    bounds: Bounds,
    /// The program's two digests, shared by every value of the same files.
    keys: &'a ProgramKeys,
    /// The units `derived` last inferred against `library` alone (no
    /// package absorbed), and the checked units of that pass: what the
    /// lowering would infer again (#2150).
    derived_checked: RefCell<Option<(Vec<i64>, Vec<crate::check::Checked>)>>,
    /// What the emitter said where the last lowering refused a unit (#2294).
    refused: RefCell<Option<tree::ComptimeRefusal>>,
}

/// **`what` as `Debug` prints it, each `Symbol(N)` written as the name it
/// stands for in `parsed`**: the numbers an interner hands out depend on the
/// order the names were met, which differs between processes, and its map
/// prints in an order its random hasher chose; the names do not.
fn named_print(parsed: &Parsed, what: &impl std::fmt::Debug) -> String {
    const SYMBOL: &str = "Symbol(";
    let printed = format!("{what:?}");
    let mut out = String::with_capacity(printed.len());
    let mut rest = printed.as_str();
    while let Some(at) = rest.find(SYMBOL) {
        out.push_str(&rest[..at + SYMBOL.len()]);
        rest = &rest[at + SYMBOL.len()..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let number = rest[..digits].parse::<usize>().ok();
        match number {
            Some(number)
                if number >= 1
                    && number <= parsed.interner.len()
                    && rest[digits..].starts_with(')') =>
            {
                let symbol = winnow_grammar::Symbol::from_index(number as u32 - 1);
                out.push_str(&format!("{:?}", parsed.text(symbol)));
            }
            _ => out.push_str(&rest[..digits]),
        }
        rest = &rest[digits..];
    }
    out.push_str(rest);
    out
}

/// **A hasher written to as text**: what `Debug` prints goes into the hash
/// without being kept.
struct HashWriter<'a>(&'a mut std::collections::hash_map::DefaultHasher);

impl std::fmt::Write for HashWriter<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        std::hash::Hasher::write(self.0, text.as_bytes());
        Ok(())
    }
}

/// `what` as one number, from everything `Debug` prints of it.
fn printed_hash(what: &impl std::fmt::Debug) -> u64 {
    use std::fmt::Write;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let _ = write!(HashWriter(&mut hasher), "{what:?}");
    std::hash::Hasher::finish(&hasher)
}

/// What a constant is remembered under: the program, its file, its name,
/// its written value, its type and the bounds of the run.
type RememberedKey = (u64, i64, String, u64, u64, u64, u64);

/// At most this many constants are remembered; past it the memory starts over.
const REMEMBERED_AT_MOST: usize = 4096;

thread_local! {
    /// **What each constant came to**: the checker, the ledger's
    /// inference and every run that works a constant out ahead ask the same
    /// constant of the same program; it is compiled and run once.
    static REMEMBERED: RefCell<BTreeMap<RememberedKey, Value>> =
        const { RefCell::new(BTreeMap::new()) };
}

impl ComputeHost<'_> {
    /// What `bound` in file `here` of type `ty` is remembered under.
    fn remembered_key(&self, here: i64, bound: &str, value: &Expr, ty: &Ty) -> RememberedKey {
        let program = *self.keys.program.get_or_init(|| printed_hash(&self.files));
        (
            program,
            here,
            bound.to_text(),
            printed_hash(value),
            printed_hash(ty),
            self.bounds.steps,
            self.bounds.bytes,
        )
    }

    /// The `nikaia.contracts` package `package` shipped (ADR-321 D8).
    fn shipped(&self, package: &str) -> Option<String> {
        let root = self
            .files
            .iter()
            .find(|parsed| parsed.package.as_deref() == Some(package))?
            .package_root
            .as_ref()?;
        std::fs::read_to_string(root.join("nikaia.contracts"))
            .ok()
            .map(|text| text.to_text())
    }

    /// `unit` kept, and its index.
    fn made(&self, unit: Option<Parsed>) -> Option<i64> {
        let mut units = self.units.borrow_mut();
        units.push(unit?);
        Some(units.len() as i64 - 1)
    }
}

impl tree::ComptimeComputeHost for ComputeHost<'_> {
    fn file_count(&self) -> i64 {
        self.files.len() as i64
    }

    fn sub_program(
        &self,
        here: i64,
        bound: &str,
        value: &Expr,
        ty: &Ty,
        known: &mut impl FnMut(&str) -> Option<Value>,
        typed: &mut impl FnMut(&str) -> Option<Ty>,
    ) -> Option<i64> {
        self.made(sub_program(
            self.files[here as usize],
            bound,
            value,
            ty,
            known,
            typed,
        ))
    }

    fn unit_without_its_constants(
        &self,
        at: i64,
        bound: &str,
        known: &mut impl FnMut(&str) -> Option<Value>,
        typed: &mut impl FnMut(&str) -> Option<Ty>,
    ) -> Option<i64> {
        self.made(unit_without_its_constants(
            self.files[at as usize],
            bound,
            known,
            typed,
        ))
    }

    fn file_words(&self, at: i64) -> &winnow_grammar::InternerContext {
        &self.files[at as usize].interner
    }

    fn file_items(&self, at: i64) -> &[crate::ast::Spanned<crate::ast::Item>] {
        &self.files[at as usize].program.items
    }

    fn library(&self) -> &crate::contracts::Ledger {
        self.library
    }

    fn constants_of_files(&self) -> BTreeSet<String> {
        constants_of(self.files.iter().copied())
    }

    fn constants_of_units(&self, units: &[i64]) -> BTreeSet<String> {
        let held = self.units.borrow();
        constants_of(units.iter().map(|&at| &held[at as usize]))
    }

    fn drop_readers(&self, unit: i64, gone: &BTreeSet<String>) -> Vec<String> {
        drop_readers(&mut self.units.borrow_mut()[unit as usize], gone)
    }

    fn value_fn_names(&self, unit: i64) -> BTreeSet<String> {
        let held = self.units.borrow();
        let unit = &held[unit as usize];
        tree::comptime_value_fn_names(&unit.program.items, &unit.interner)
    }

    fn unit_pieces(&self, unit: i64) -> Vec<tree::ComptimePiece> {
        let held = self.units.borrow();
        let unit = &held[unit as usize];
        tree::comptime_pieces(&unit.program.items, &unit.interner)
    }

    fn keep_items(&self, unit: i64, kept: &[bool]) {
        tree::comptime_items_kept(
            &mut self.units.borrow_mut()[unit as usize].program.items,
            kept,
        );
    }

    fn unit_package(&self, unit: i64) -> Option<String> {
        self.units.borrow()[unit as usize].package.clone()
    }

    fn by_package(&self, units: &[i64]) -> BTreeMap<String, crate::contracts::Ledger> {
        let held = self.units.borrow();
        let refs: Vec<&Parsed> = units.iter().map(|&at| &held[at as usize]).collect();
        by_package(&refs)
    }

    fn shipped_ledger(&self, package: &str) -> Option<String> {
        self.shipped(package)
    }

    fn trace(&self, said: &str) {
        block_on(nikaia_compiler::project_settings::project_settings_trace(
            crate::project::TRACE_VAR,
            None,
            false,
            said,
            &crate::project::SettingsHost,
        ));
    }

    fn derived(
        &self,
        units: &[i64],
        packages: &BTreeMap<String, crate::contracts::Ledger>,
    ) -> crate::contracts::Ledger {
        use crate::contracts::LedgerOps;
        let with_packages = with_packages(self.library, packages);
        let held = self.units.borrow();
        let refs: Vec<&Parsed> = units.iter().map(|&at| &held[at as usize]).collect();
        let (ledger, checked) =
            crate::contracts::Ledger::infer_package_checked(&refs, &with_packages);
        // **Kept for the lowering** (#2150): against `library` alone, it is
        // the pass the emitter would run over the same units again.
        *self.derived_checked.borrow_mut() = packages
            .is_empty()
            .then(|| (units.iter().copied().collect(), checked));
        ledger
    }

    fn lowered_alone(
        &self,
        unit: i64,
        derived: &crate::contracts::Ledger,
    ) -> Option<tree::ComptimeLowered> {
        let held = self.units.borrow();
        let parsed = &held[unit as usize];
        // **The ledger `derived` made is the emitter's own** where it was
        // inferred over this unit against `std` alone: `emit_program` infers
        // exactly that, twice (#2150).
        let std = crate::contracts::std_ledger();
        let against_std = std::ptr::eq(self.library, std) || self.library == std;
        let checked = self
            .derived_checked
            .borrow_mut()
            .take()
            .filter(|(at, _)| against_std && at.as_slice() == [unit]);
        match checked {
            Some((_, checked)) => {
                crate::emit::emit_program_inferred(parsed, counted(), derived.clone(), &checked)
            }
            None => crate::emit::emit_program(parsed, counted()),
        }
        .map_err(|error| *self.refused.borrow_mut() = Some(refusal_of(&error, unit)))
        .ok()
        .map(rows_of)
    }

    fn lowered_units(
        &self,
        units: &[i64],
        here: i64,
        derived: &crate::contracts::Ledger,
        packages: &BTreeMap<String, crate::contracts::Ledger>,
    ) -> Option<tree::ComptimeLowered> {
        let held = self.units.borrow();
        let refs: Vec<&Parsed> = units.iter().map(|&at| &held[at as usize]).collect();
        // **The trust's pass is `derived`'s** (#2150) where that ran over the
        // entry's package, in this order, against `library` alone.
        let home = &held[units[here as usize] as usize].package;
        let beside: Vec<i64> = units
            .iter()
            .copied()
            .filter(|&at| &held[at as usize].package == home)
            .collect();
        let checked = self
            .derived_checked
            .borrow_mut()
            .take()
            .filter(|(at, _)| *at == beside);
        lowered_units(
            &refs,
            here as usize,
            counted(),
            derived,
            packages,
            self.library,
            checked.as_ref().map(|(_, checked)| checked.as_slice()),
        )
        .map_err(|refused| {
            // **The refused unit by its file** (#2294), not its place here.
            *self.refused.borrow_mut() = refused.map(|refused| tree::ComptimeRefusal {
                unit: units[refused.unit as usize],
                ..refused
            });
        })
        .ok()
        .map(rows_of)
    }

    fn lowering_refused(&self) -> Option<tree::ComptimeRefusal> {
        self.refused.borrow_mut().take()
    }

    fn dump(&self, unit: i64, ty: &Ty, out: &mut String) -> Option<Wall> {
        let held = self.units.borrow();
        let unit = &held[unit as usize];
        use nikaia_compiler::grammar_run as run;
        // **The types of the files beside it too** (#2255): a file of the
        // same package under the names it writes, a dependency's under
        // `package::Name`, as the program names them.
        let mut shapes = run::grammar_run_shapes(
            &unit.interner,
            &unit.aliases,
            &unit.program,
            crate::contracts::std_ledger(),
        );
        let mut packages = BTreeMap::new();
        for file in self.files {
            if file.package == unit.package {
                run::grammar_run_shapes_add(
                    &file.interner,
                    &file.aliases,
                    &file.program,
                    &mut shapes,
                );
            } else if let Some(package) = &file.package {
                let into = packages
                    .entry(package.clone())
                    .or_insert_with(run::grammar_run_shapes_empty);
                run::grammar_run_shapes_add(&file.interner, &file.aliases, &file.program, into);
            }
        }
        for (package, beside) in &packages {
            run::grammar_run_shapes_qualified(beside, package, &mut shapes);
        }
        run::grammar_run_dump_shaped(&shapes, ty, out)
    }

    fn bounds(&self) -> (u64, u64) {
        (self.bounds.steps, self.bounds.bytes)
    }

    fn run_comptime(&self, program: &str, bound: &str, answer: &mut String) -> Option<Wall> {
        match self.build_time_dir.run_comptime(program, bound) {
            Ok(text) => {
                *answer = text;
                None
            }
            Err(wall) => Some(wall),
        }
    }

    fn decode(&self, text: &str) -> Option<Value> {
        crate::grammar_run::decode(text).ok()
    }

    fn enter_ahead(&self, bound: &str) -> bool {
        AHEAD.with(|held| held.borrow_mut().insert(bound.to_text()))
    }

    fn is_ahead(&self, name: &str) -> bool {
        AHEAD.with(|held| held.borrow().contains(name))
    }

    fn leave_ahead(&self, bound: &str) {
        AHEAD.with(|held| held.borrow_mut().remove(bound));
    }

    fn remembered(&self, here: i64, bound: &str, value: &Expr, ty: &Ty) -> Option<Value> {
        let key = self.remembered_key(here, bound, value, ty);
        REMEMBERED.with(|held| held.borrow().get(&key).cloned())
    }

    fn value_key(&self, here: i64, bound: &str, value: &Expr, ty: &Ty) -> String {
        let Some(stamp) = self.build_time_dir.bundle_stamp() else {
            return String::new();
        };
        let sources = self.keys.sources.get_or_init(|| {
            let mut printed = String::new();
            for parsed in self.files {
                printed.push_str(&format!("{:?}\n", parsed.package));
                // Where the file stands, for a run that asks (ADR-source-place-v1).
                printed.push_str(&parsed.origin.stamp());
                printed.push_str(&named_print(parsed, &parsed.program));
                printed.push('\n');
            }
            // **And the ledgers the packages shipped** (ADR-321 D8): a value
            // kept is one whose packages agreed, and only with these.
            let packages: BTreeSet<&str> = self
                .files
                .iter()
                .filter_map(|parsed| parsed.package.as_deref())
                .collect();
            for package in packages {
                if let Some(text) = self.shipped(package) {
                    printed.push_str(&text);
                    printed.push('\n');
                }
            }
            nikaia_std::hash::sha256_hex(printed.as_bytes()).to_text()
        });
        let file = self.files[here as usize];
        // **The level and the target's architecture** (ADR-371 D6): each
        // architecture's baseline is the empty level, so without the
        // architecture an aarch64 build read an x86-64 build's `target::has`.
        let level = CPU_LEVEL
            .lock()
            .map(|held| held.clone())
            .unwrap_or_default();
        let arch = cpu_arch();
        format!(
            "{sources}\n{here}\n{bound}\n{}\n{}\n{}\n{}\n{}\n{}\n{stamp}\n{level}\n{arch}",
            named_print(file, value),
            named_print(file, ty),
            self.bounds.steps,
            self.bounds.bytes,
            crate::compiler_identity(),
            toolchain(),
        )
    }

    fn user_cache_dir(&self) -> PathBuf {
        orchestrator::cache::Layout::user_cache_dir()
    }

    fn use_entry(&self, at: &Path) {
        orchestrator::cache::use_entry(at);
    }

    fn unique_beside(&self, path: &Path) -> PathBuf {
        unique_beside(path)
    }

    fn remember(&self, here: i64, bound: &str, value: &Expr, ty: &Ty, came_to: &Value) {
        let key = self.remembered_key(here, bound, value, ty);
        REMEMBERED.with(|held| {
            let mut held = held.borrow_mut();
            if held.len() >= REMEMBERED_AT_MOST {
                held.clear();
            }
            held.insert(key, came_to.clone());
        });
    }

    fn comptimes_of(&self, at: i64) -> Vec<tree::ComptimeDeclared> {
        let file = self.files[at as usize];
        tree::comptime_declared_of(&file.program.items, &file.interner)
    }

    fn folded(
        &self,
        at: i64,
        value: &Expr,
        known: &mut impl FnMut(&str) -> Option<Value>,
    ) -> Option<Value> {
        let reads = crate::assets::Reads::none();
        let known = std::cell::RefCell::new(known);
        let so_far = |name: &str| (known.borrow_mut())(name);
        crate::build_eval_host::evaluate(
            value,
            self.files[at as usize],
            self.files,
            &reads,
            &so_far,
            // The thread holds the ones this run reads (`compute`).
            None,
        )
        .ok()
    }

    fn ty_of(&self, at: i64, written: &crate::ast::Type) -> Ty {
        self.files[at as usize].written_ty(written)
    }
}

thread_local! {
    /// The constants being worked out ahead, so that a ring of them ends.
    static AHEAD: std::cell::RefCell<BTreeSet<String>> =
        const { std::cell::RefCell::new(BTreeSet::new()) };
}

/// A run's lowering is built with its steps counted (ADR-321 D7). It writes
/// no allocator: the bundle it links already has one (`LIVE`, ADR-321 D7), and
/// a second is a rustc error.
fn counted() -> crate::emit::Build {
    crate::emit::Build {
        counts_steps: true,
        counts_heap: false,
        ..Default::default()
    }
}

/// `lowered`'s text and its source map's rows, as `comptime_driven` reads
/// them.
/// **What the emitter said** where it refused unit `unit` (#2294): its
/// words and the byte it named.
fn refusal_of(error: &anyhow::Error, unit: i64) -> tree::ComptimeRefusal {
    match crate::diagnostics::refusal_at(error) {
        Some((at, message)) => tree::ComptimeRefusal {
            message,
            at: at as i64,
            unit,
        },
        None => tree::ComptimeRefusal {
            message: error.to_text(),
            at: -1,
            unit,
        },
    }
}

fn rows_of(lowered: crate::emit::Lowered) -> tree::ComptimeLowered {
    let rows = lowered
        .map
        .rows()
        .map(|(generated, byte, unit)| (generated as i64, byte as i64, unit as i64))
        .collect();
    tree::ComptimeLowered {
        rust: lowered.rust,
        rows,
    }
}

// --- the defaults a ledger records -------------------------------------------

thread_local! {
    /// **Where an option's default is compiled** while a ledger is inferred
    /// ([ADR-option-default-v1](../../../docs/specification/adr/adr-option-default-v1.md) D1, ADR-321 D1): the
    /// build-time directory of the build that reads the program, for as long as it reads it.
    /// The inference has no `Reads` of its own; a build sets this around the read,
    /// and a caller that sets nothing gets the interpreter, as before.
    ///
    /// **One per thread**, because the inference runs on the thread that reads:
    /// two builds side by side, as the tests are, each keep their own.
    static DEFAULTS: std::cell::RefCell<Option<std::sync::Arc<crate::grammar_run::BuildTimeDir>>> =
        const { std::cell::RefCell::new(None) };
}

/// Read a program with `at` as the build-time directory its defaults are compiled in.
pub fn defaults_compiled_in<R>(at: Option<&Path>, read: impl FnOnce() -> R) -> R {
    let build_time_dir = at.map(|at| std::sync::Arc::new(crate::grammar_run::BuildTimeDir::at(at)));
    let before = DEFAULTS.with(|held| std::mem::replace(&mut *held.borrow_mut(), build_time_dir));
    let out = read();
    DEFAULTS.with(|held| *held.borrow_mut() = before);
    out
}

thread_local! {
    /// **The defaults the program's ledger recorded**, while a run's
    /// sub-program is inferred (#468): the same functions, so the same
    /// values, read rather than computed a second time.
    static KNOWN: std::cell::RefCell<Option<crate::contracts::Ledger>> =
        const { std::cell::RefCell::new(None) };
}

/// **The defaults a grammar run's sub-program reads** (#5013): none is
/// compiled again, as in [`compute`], and what `recorded` holds is read;
/// without it, what the run around it already reads.
pub(crate) fn defaults_of_a_grammar_run<R>(
    recorded: Option<crate::contracts::Ledger>,
    run: impl FnOnce() -> R,
) -> R {
    defaults_compiled_in(None, || match recorded {
        Some(recorded) => defaults_known_from(recorded, run),
        None => run(),
    })
}

/// **The defaults a run over `files` reads** (`bt_known_defaults`): those of
/// `own`, the ledger of the package `file` stands in, and those `library`
/// holds of the other packages.
pub(crate) fn recorded_defaults(
    own: &crate::contracts::Ledger,
    library: &crate::contracts::Ledger,
    file: &Parsed,
    files: &[&Parsed],
) -> crate::contracts::Ledger {
    let packages: BTreeSet<String> = files
        .iter()
        .filter(|other| other.package != file.package)
        .filter_map(|other| other.package.clone())
        .collect();
    nikaia_compiler::build_eval::bt_known_defaults(own, file.package.as_deref(), library, &packages)
}

/// Read with the defaults `recorded` holds as the ones the inference takes.
fn defaults_known_from<R>(recorded: crate::contracts::Ledger, read: impl FnOnce() -> R) -> R {
    let before = KNOWN.with(|held| held.borrow_mut().replace(recorded));
    let out = read();
    KNOWN.with(|held| *held.borrow_mut() = before);
    out
}

/// **What a build set on this thread around the program it reads**, taken
/// to a worker thread (#1949): the build-time directory defaults are
/// compiled in, the defaults a ledger recorded, the constants being
/// worked out ahead and the grammar runs it is inside of. A pass that proves the units of a package on every core
/// ([`crate::proofs::in_parallel`]) answers on each worker as on the thread
/// that started it.
pub(crate) struct Carried {
    defaults: Option<std::sync::Arc<crate::grammar_run::BuildTimeDir>>,
    known: Option<crate::contracts::Ledger>,
    ahead: BTreeSet<String>,
    running: Vec<(usize, String)>,
}

/// This thread's [`Carried`].
pub(crate) fn carried() -> Carried {
    Carried {
        defaults: DEFAULTS.with(|held| held.borrow().clone()),
        known: KNOWN.with(|held| held.borrow().clone()),
        ahead: AHEAD.with(|held| held.borrow().clone()),
        running: crate::grammar_run::running(),
    }
}

impl Carried {
    /// `run` with what `self` holds set on this thread, and what was set
    /// before put back after.
    pub(crate) fn within<R>(&self, run: impl FnOnce() -> R) -> R {
        let defaults =
            DEFAULTS.with(|held| std::mem::replace(&mut *held.borrow_mut(), self.defaults.clone()));
        let known =
            KNOWN.with(|held| std::mem::replace(&mut *held.borrow_mut(), self.known.clone()));
        let ahead =
            AHEAD.with(|held| std::mem::replace(&mut *held.borrow_mut(), self.ahead.clone()));
        let out = crate::grammar_run::running_within(self.running.clone(), run);
        DEFAULTS.with(|held| *held.borrow_mut() = defaults);
        KNOWN.with(|held| *held.borrow_mut() = known);
        AHEAD.with(|held| *held.borrow_mut() = ahead);
        out
    }
}

/// What the program's ledger recorded for option `at` of `key` - qualified
/// by the package for one that is not the program's - where a run's
/// sub-program is being read and the ledger holds a value; with `field`, for
/// field `at` of the struct `key`.
pub(crate) fn known_default(
    package: Option<&str>,
    key: &str,
    at: usize,
    field: bool,
) -> Option<String> {
    KNOWN.with(|held| {
        held.borrow().as_ref().and_then(|ledger| {
            nikaia_compiler::build_eval::bt_known_default(ledger, package, key, at as i64, field)
        })
    })
}

/// The build-time directory defaults are compiled in now, where a build set one.
pub(crate) fn defaults_build_time_dir() -> Option<std::sync::Arc<crate::grammar_run::BuildTimeDir>>
{
    DEFAULTS.with(|held| held.borrow().clone())
}

/// **What a build-time run may spend** ([ADR-321](../../../docs/specification/adr/adr-321.md)
/// D7, D10): counted steps and bytes live at once. How a `comptime` raises
/// either is not decided (D11); a build-time directory carries them, so that this
/// compiler's own tests can ask for less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub steps: u64,
    pub bytes: u64,
}

impl Default for Bounds {
    /// Ten billion steps (D7) and 4 GiB (D10).
    fn default() -> Bounds {
        Bounds {
            steps: 10_000_000_000,
            bytes: 4 << 30,
        }
    }
}

// --- compiling and running -----------------------------------------------------
//
// **The bundle and the run are Nikaia's** (`tools/comptime_bundle.nika`,
// K3b): what stays here is the `Bundle` the other modules read, the state
// this process holds (the CPU level, the programs that did not compile, the
// toolchain's answers), Cargo's JSON, and the child's spawn with its progress
// note; each `pub(crate)` function is a forward.

use nikaia_compiler::comptime_bundle::{
    self as moved, ComptimeBundle, ComptimeBundleHost, ComptimeBundleRan,
};
use nikaia_std::rt::exec::block_on;

/// **The dynamic library build-time code links against** (D3): one crate that
/// names `std` and the grammar runtime a program's `grammar` lowers to, built
/// by Cargo from the same compiled dependencies as anything else in the
/// build-time directory.
#[derive(Debug)]
pub(crate) struct Bundle {
    /// The library itself.
    pub(crate) dylib: PathBuf,
    /// Each crate it names, as Cargo compiled it, which `rustc` is pointed at
    /// so that a path `nikaia_std::…` resolves in every module; the code is
    /// the library's.
    pub(crate) rlibs: Vec<(String, PathBuf)>,
    /// Where the libraries it was built from are: each directory Cargo put
    /// one in, `std`'s first (#2136).
    pub(crate) deps: Vec<PathBuf>,
    /// What changes when the library is rebuilt: part of every key.
    pub(crate) stamp: String,
    /// Where the toolchain's own `std` is, which a program linked with
    /// `prefer-dynamic` loads - and beside which the toolchain's `rustc` is.
    pub(crate) libdir: PathBuf,
}

impl From<ComptimeBundle> for Bundle {
    fn from(held: ComptimeBundle) -> Self {
        Bundle {
            dylib: held.dylib,
            rlibs: held.rlibs,
            deps: held.deps,
            stamp: held.stamp,
            libdir: held.libdir,
        }
    }
}

impl From<&Bundle> for ComptimeBundle {
    fn from(held: &Bundle) -> Self {
        ComptimeBundle {
            dylib: held.dylib.clone(),
            rlibs: held.rlibs.clone(),
            deps: held.deps.clone(),
            stamp: held.stamp.clone(),
            libdir: held.libdir.clone(),
        }
    }
}

/// Build the bundle, or say why it could not be built
/// (`comptime_bundle_bundle`): once per machine, under the user cache.
///
/// **After the build started ahead has ended** (#4407): that one writes the
/// record this one then reads, so two builds of the bundle never run at once.
pub(crate) fn bundle(_build_time_dir: &Path) -> Result<Bundle, String> {
    ahead_ended();
    bundle_now()
}

fn bundle_now() -> Result<Bundle, String> {
    block_on(moved::comptime_bundle_bundle(&BundleHost))
        .map(Bundle::from)
        .map_err(|e| e.split().0.to_text())
}

/// **The bundle's build started ahead, on its own worker** (#4407): a
/// platform primitive (ADR-platform-layer-v1), the spawn and nothing else.
/// When to start it is Nikaia's (`comptime_bundle_wanted`).
static BUNDLE_AHEAD: std::sync::Mutex<Option<std::thread::JoinHandle<()>>> =
    std::sync::Mutex::new(None);

/// Start building the bundle on a worker of its own, where none is running.
/// What it builds is what [`bundle`] would: it ends by writing the record.
pub(crate) fn bundle_ahead() {
    let Ok(mut held) = BUNDLE_AHEAD.lock() else {
        return;
    };
    if held.is_some() {
        return;
    }
    *held = std::thread::Builder::new()
        .name(std::string::String::from("comptime-bundle"))
        .spawn(|| {
            let _ = bundle_now();
        })
        .ok();
}

/// Wait for the build started ahead, where one was. The lock is held while
/// it is waited for, so a second caller waits for the same end.
pub(crate) fn ahead_ended() {
    if let Ok(mut held) = BUNDLE_AHEAD.lock()
        && let Some(running) = held.take()
    {
        let _ = running.join();
    }
}

/// Start the bundle ahead where one of `parsed`'s files runs code at build
/// time (`comptime_bundle_wanted`).
pub(crate) fn bundle_ahead_for<'a>(parsed: impl IntoIterator<Item = &'a Parsed>) {
    if parsed
        .into_iter()
        .any(|parsed| moved::comptime_bundle_wanted(&parsed.program.items))
    {
        bundle_ahead();
    }
}

/// **The bundle `nikaia run` links a program against**
/// (`comptime_bundle_run_bundle`), found from its record without starting
/// Cargo while what it was built from is unchanged: the counting one, or
/// the plain one for a program that counts nothing (ADR-327 D9 as amended).
pub(crate) fn run_bundle(counting: bool) -> Result<Bundle, String> {
    block_on(moved::comptime_bundle_run_bundle(counting, &BundleHost))
        .map(Bundle::from)
        .map_err(|e| e.split().0.to_text())
}

/// **What `tools/comptime_bundle.nika` asks of the compiler** (K3b).
struct BundleHost;

impl ComptimeBundleHost for BundleHost {
    fn std_dir(&self) -> PathBuf {
        crate::sysroot::Sysroot::resolve().std_dir()
    }

    fn compiler(&self) -> String {
        crate::compiler_identity().to_text()
    }

    fn rustc_version(&self) -> String {
        rustc_version().to_text()
    }

    fn runtime_dependencies(&self, named: &str) -> Vec<(String, String)> {
        crate::project::runtime_dependencies_for(named)
    }

    fn user_cache_dir(&self) -> PathBuf {
        orchestrator::cache::Layout::user_cache_dir()
    }

    fn use_entry(&self, at: &Path) {
        orchestrator::cache::use_entry(at);
    }

    fn shared_target(&self) -> PathBuf {
        crate::project::build_time_tree().0
    }

    fn build_target(&self) -> String {
        crate::project::build_time_tree().1
    }

    fn where_tools_start(&self) -> PathBuf {
        orchestrator::cache::Layout::where_tools_start()
    }

    fn toolchain(&self) -> String {
        toolchain().to_text()
    }

    fn target_libdir(&self) -> String {
        target_libdir().to_text()
    }

    fn cpu_level(&self) -> String {
        cpu_level()
    }

    fn cpu_arch(&self) -> String {
        cpu_arch()
    }

    fn not_built(&self, key: &str) -> Option<String> {
        NOT_BUILT
            .lock()
            .ok()
            .and_then(|held| held.get(key).cloned())
    }

    fn remember_not_built(&self, key: &str, detail: &str) {
        if let Ok(mut held) = NOT_BUILT.lock() {
            held.insert(key.to_text(), detail.to_text());
        }
    }

    fn unique_beside(&self, path: &Path) -> PathBuf {
        unique_beside(path)
    }

    fn run_child(
        &self,
        binary: &Path,
        level: &str,
        arch: &str,
        libraries: &[PathBuf],
        name: &str,
    ) -> Result<ComptimeBundleRan, Box<dyn std::error::Error>> {
        let mut libraries = libraries.to_vec();
        if let Some(held) = std::env::var_os(LIBRARY_PATH) {
            libraries.extend(std::env::split_paths(&held));
        }
        let child = Command::new(binary)
            .env("RUST_BACKTRACE", "0")
            .env(nikaia_std::target::LEVEL_VAR, level)
            .env(nikaia_std::target::ARCH_VAR, arch)
            .env(LIBRARY_PATH, std::env::join_paths(libraries)?)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;
        let ran = waited(child, name)?;
        Ok(ComptimeBundleRan {
            success: ran.status.success(),
            stdout: String::from_utf8_lossy(&ran.stdout).to_text(),
            stderr: String::from_utf8_lossy(&ran.stderr).to_text(),
            status: ran.status.to_text(),
        })
    }
}

/// **The CPU level this process builds for** (ADR-371 D6), as
/// `Settings::cpu_key` resolves it: empty for the baseline, `native=...` for
/// this machine. Set by the lowering before it checks a program.
static CPU_LEVEL: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// **The architecture of the target this process builds for** (ADR-371 D6),
/// the first part of its triple: the table the level is read in. Empty for
/// this machine's.
static CPU_ARCH: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// The level `CPU_LEVEL` names, empty for the baseline.
pub(crate) fn cpu_level() -> String {
    CPU_LEVEL
        .lock()
        .map(|held| held.clone())
        .unwrap_or_default()
}

/// The architecture `CPU_ARCH` names, this machine's where it is empty.
pub(crate) fn cpu_arch() -> String {
    CPU_ARCH
        .lock()
        .ok()
        .map(|held| held.clone())
        .filter(|held| !held.is_empty())
        .unwrap_or_else(|| std::env::consts::ARCH.to_text())
}

/// The lowering that follows builds for the CPU level `key` of the target
/// `triple`.
pub(crate) fn build_for_cpu(key: String, triple: &str) {
    if let Ok(mut held) = CPU_LEVEL.lock() {
        *held = key;
    }
    if let Ok(mut held) = CPU_ARCH.lock() {
        *held = triple.split('-').next().unwrap_or_default().to_text();
    }
}

/// **Compile and run one build-time program** (`comptime_bundle_run`), or
/// hand back what it said when it ran before: its standard output, or
/// `Wall::Refused` with what it wrote where it stopped. Keyed on the program,
/// the toolchain and the bundle (D4).
pub(crate) fn run(at: &Path, bundle: &Bundle, program: &str, name: &str) -> Result<String, Wall> {
    block_on(moved::comptime_bundle_run(
        at,
        &ComptimeBundle::from(bundle),
        program,
        name,
        &BundleHost,
    ))
    .map_err(|e| e.split().0)
}

/// The programs this process could not compile, by their key, with what
/// `rustc` said.
static NOT_BUILT: std::sync::Mutex<BTreeMap<String, String>> =
    std::sync::Mutex::new(BTreeMap::new());

/// **The run, waited for, and named while it takes long**
/// ([ADR-321](../../../docs/specification/adr/adr-321.md) D12): after a few
/// seconds the build says which `comptime` is still running and for how long.
/// A message, never a bound.
fn waited(mut child: std::process::Child, name: &str) -> std::io::Result<std::process::Output> {
    use std::io::Read;
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let out = std::thread::spawn(move || {
        let mut held = std::vec::Vec::new();
        if let Some(pipe) = stdout.as_mut() {
            let _ = pipe.read_to_end(&mut held);
        }
        held
    });
    let err = std::thread::spawn(move || {
        let mut held = std::vec::Vec::new();
        if let Some(pipe) = stderr.as_mut() {
            let _ = pipe.read_to_end(&mut held);
        }
        held
    });
    let began = std::time::Instant::now();
    let mut next = std::time::Duration::from_secs(5);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if began.elapsed() >= next {
            eprintln!(
                "note: `{name}` is still being computed while the program is built ({} s)",
                began.elapsed().as_secs()
            );
            next += std::time::Duration::from_secs(10);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    Ok(std::process::Output {
        status,
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
    })
}

/// The variable the loader reads for where libraries are.
#[cfg(target_os = "macos")]
const LIBRARY_PATH: &str = "DYLD_LIBRARY_PATH";
#[cfg(windows)]
const LIBRARY_PATH: &str = "PATH";
#[cfg(not(any(target_os = "macos", windows)))]
const LIBRARY_PATH: &str = "LD_LIBRARY_PATH";

pub(crate) fn rustc() -> String {
    std::env::var("RUSTC").map_or_else(|_| String::from("rustc"), String::from)
}

/// What the toolchain says of itself, once per process
/// (`comptime_bundle_toolchain`): read from the user cache while the stamp of
/// what decides the toolchain is unchanged, so that a check whose answers are
/// on disk starts no `rustc` (#2151).
fn toolchain_answers() -> &'static moved::ComptimeBundleToolchain {
    static HELD: OnceLock<moved::ComptimeBundleToolchain> = OnceLock::new();
    HELD.get_or_init(|| block_on(moved::comptime_bundle_toolchain(&BundleHost)))
}

/// `rustc -vV`: the toolchain a key is about.
pub(crate) fn toolchain() -> &'static str {
    &toolchain_answers().verbose
}

/// `rustc --version`, of the same `rustc` as `toolchain` (`RUSTC` first),
/// read from the user cache like `toolchain` (#2151): a `nikaia run` keys
/// its program on it and starts no `rustc` while the toolchain is unchanged
/// (#2421).
pub(crate) fn rustc_version() -> &'static str {
    &toolchain_answers().version
}

/// Where the toolchain's own `std` is, which a program linked with
/// `prefer-dynamic` loads.
pub(crate) fn target_libdir() -> &'static str {
    static HELD: OnceLock<String> = OnceLock::new();
    HELD.get_or_init(|| {
        Command::new(rustc())
            .current_dir(orchestrator::cache::Layout::where_tools_start())
            .args(["--print", "target-libdir"])
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_text())
            .unwrap_or_default()
    })
}

/// Written only when it changed, so that Cargo's freshness keeps working,
/// and whole or not at all (`comptime_bundle_write_if_changed`).
pub(crate) fn write_if_changed(path: &Path, text: &str) -> Result<(), String> {
    block_on(moved::comptime_bundle_write_if_changed(
        path,
        text,
        &unique_beside(path),
    ))
    .map_err(|e| e.split().0.to_text())
}

/// A path beside `path` that no other build writes at the same time.
pub(crate) fn unique_beside(path: &Path) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.{n}.partial", std::process::id()));
    path.with_file_name(name)
}
