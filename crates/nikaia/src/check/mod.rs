#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/check/mod.rs
//
// The type checker.
//
// It answers one question per construct - "are these two types the same?" - and
// it answers it only where both sides are written down. That is the whole
// design, and `contracts::ty::Ty::Unknown` is what makes it honest: Stage 0 has
// no signatures for the Rust half of `std`, and a checker that guessed at
// `push_str`, `entry` or `chars` would report errors that are not there. So
// every rule below has the same shape - infer both sides, and report only when
// **both are known and they disagree**.
//
// What it therefore promises, exactly:
//
//   * it never rejects a program that is correct;
//   * what it catches grows as the ledger grows, without this file changing.
//
// The second is the point of building it on the ledger (ADR-020) rather than
// beside it. A program's own functions are checked because `Ledger::infer` read
// their signatures out of the source; `std`'s are checked because
// `std.contracts` writes them down; a package's will be because a package ships
// its ledger (Part III, 13.5). One mechanism, three sources.
//
// Spans are the enclosing statement's, as they are for the `sync` check:
// expression-level spans are open work in the parser, and a caret on the right
// line is worth more than none at all.

mod core;
mod host;
use crate::contracts::LedgerOps;
use std::collections::{BTreeMap, BTreeSet};

use crate::assets::Reads;
use crate::ast::{Expr, Item};
use crate::contracts::ty::TyOps;
use crate::contracts::{FieldContract, Ledger, ty::Ty};
use crate::fold::Constant;
use crate::parser::Parsed;
use nikaia_compiler::check_flow::{CheckConstant, CheckFlow};
use nikaia_compiler::check_items;
pub use nikaia_compiler::check_state::{
    CheckFinding as Finding, CheckLabel as Label, CheckSeverity as Severity,
};
use nikaia_compiler::check_state::{CheckState, CheckWorld};
use nikaia_compiler::check_walked;
use nikaia_compiler::check_widen::{self};
use nikaia_compiler::parsed_view::ParsedView;
use nikaia_compiler::ty::MethodIndex;

/// A finding's code as the `&'static str` the compiler's tables and its tests
/// compare: each code is kept once for the life of the process.
pub trait CodeOps {
    fn code_str(&self) -> &'static str;
}

impl CodeOps for Finding {
    fn code_str(&self) -> &'static str {
        static CODES: std::sync::Mutex<BTreeSet<&'static str>> =
            std::sync::Mutex::new(BTreeSet::new());
        let mut codes = CODES
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(kept) = codes.get(self.code.as_str()) {
            return kept;
        }
        let kept: &'static str = Box::leak(Box::<str>::from(self.code.as_str()));
        codes.insert(kept);
        kept
    }
}

/// What one pass of the checker learned: its findings, the facts the emitter
/// reads (`tools/check_facts.nika`), and what each function calls.
#[derive(Debug, Clone)]
pub struct Checked {
    /// Every mistake it is sure about.
    pub findings: Vec<Finding>,
    /// What the emitter reads, by the id of the node each is about.
    pub facts: CheckFacts,
    /// What each function calls through a method (ADR-288 D2).
    pub methods: BTreeMap<String, MethodCalls>,
    /// What code stored in a function field reaches (ADR-230 D1).
    pub stored_code: BTreeMap<String, StoredCode>,
}

impl Default for Checked {
    fn default() -> Checked {
        Checked {
            findings: Vec::new(),
            facts: CheckFacts::empty(),
            methods: BTreeMap::new(),
            stored_code: BTreeMap::new(),
        }
    }
}

pub use nikaia_compiler::check_facts::{
    CheckFacts, FactClaim as Claim, FactKeyForm as KeyForm, FactNarrowing as Narrowing,
    FactPausing as PausingEntry, FactViewed as Viewed, FactWrap as Wrap,
};
pub use nikaia_compiler::check_state::{
    CheckCallsInATask as CallsInATask, CheckMethodCalls as MethodCalls,
    CheckStoredCode as StoredCode,
};

/// Every type mistake the ledgers are enough to see, and every loop that can
/// fail.
///
/// For one file. A program of several (Part I, 9.1) uses [`check_program`],
/// which additionally knows which names are *modules* - and therefore which
/// qualified calls cross a file boundary.
pub fn check(parsed: &Parsed, own: &Ledger, library: &Ledger) -> Checked {
    check_program(parsed, own, library, &BTreeSet::new())
}

/// **What moved in a contract since the committed ledger**, keyed by the
/// callee's name: the errors it newly throws
/// ([ADR-308](../../docs/specification/adr/adr-308.md) D11), and the parameters
/// whose `keeps` changed on a type whose teardown does something
/// ([ADR-297](../../docs/specification/adr/adr-297.md) D12).
///
/// Empty for every build that has nothing to compare — a first build, a loose
/// file, a package whose ledger is not committed yet — which is the honest
/// answer: nothing was written against the old contract, so nothing has
/// changed for anybody.
#[derive(Debug, Clone, Default)]
pub struct Newly {
    /// The errors each callee throws now and did not.
    pub throws: BTreeMap<String, Vec<String>>,
    /// The parameters each callee keeps now and did not, or keeps no longer.
    pub keeps: BTreeMap<String, Vec<Kept>>,
    /// The impls that keep each parameter of a trait method of the package
    /// (ADR-277 D17): what a lending caller's refusal names.
    pub keepers: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

/// **A parameter whose `keeps` moved** (ADR-297 D12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// The parameter, as the callee's signature names it.
    pub param: String,
    /// `true` where the callee keeps it now and did not; `false` where it kept
    /// it and only reads it now.
    pub now: bool,
    /// The parameter's type, whose teardown does something.
    pub ty: String,
}

impl Newly {
    /// Nothing moved.
    pub fn new() -> Newly {
        Newly::default()
    }
}

/// A map of newly thrown errors is a `Newly` about errors alone.
impl FromIterator<(String, Vec<String>)> for Newly {
    fn from_iter<I: IntoIterator<Item = (String, Vec<String>)>>(items: I) -> Newly {
        Newly {
            throws: items.into_iter().collect(),
            keeps: BTreeMap::new(),
            keepers: Default::default(),
        }
    }
}

/// The same, for one file of a program made of several.
///
/// `modules` is what the program is made of, and it is the whole difference: a
/// qualified call is either into another **module**, where Part I 9.2 says
/// `pub` decides, or into a **type** (`Stats::new`), where it does not. Without
/// the set there is no telling those apart, and a private constructor called in
/// its own file would be reported as a privacy violation.
pub fn check_program(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    modules: &BTreeSet<String>,
) -> Checked {
    check_against(
        parsed,
        &[],
        own,
        library,
        modules,
        &Newly::new(),
        &Reads::none(),
    )
}

/// The same, told what a callee has newly gained since the committed ledger
/// ([ADR-308](../../docs/specification/adr/adr-308.md) D11).
///
/// **A second entry point rather than a parameter on the first**, because the
/// answer is a fact about the *build* — two ledgers, one of them on disk — and
/// every other caller of `check_program` is handed one program and no history.
/// An empty map is what they all pass, and an empty map says nothing.
pub fn check_against<'a>(
    parsed: &'a Parsed,
    // **The program's other files**, for the one question that needs a body
    // rather than a contract: a `comptime` calling across a file boundary
    // ([ADR-287](../../docs/specification/adr/adr-287.md) D6). Empty for a
    // caller that has one file, which is every test and every `nikaia lower`
    // outside a project.
    beside: &'a [&'a Parsed],
    own: &'a Ledger,
    library: &'a Ledger,
    modules: &BTreeSet<String>,
    newly: &'a Newly,
    // **What this build may read while it builds**
    // ([ADR-310](../../docs/specification/adr/adr-310.md)). The same shape as
    // `beside`, and for the same reason: it is a fact about the *build* that no
    // ledger can carry, and a caller with nothing to say passes
    // [`assets::Reads::none`], which is D1 — a build given no list reads
    // nothing.
    reads: &'a Reads,
) -> Checked {
    check_against_in(parsed, beside, own, library, modules, newly, reads, None)
}

/// **What every file check of a package reads alike** (#2685): the views
/// pass's `ResultPackage` (from the ledgers alone), what the package's
/// files read and declare (`check_program_package`: the names read,
/// ADR-327 D17; the field walks, ADR-304 D4; the members boxed, ADR-246 D1),
/// and what the tether's buffer plans ask of the package (the views its
/// units declare, the ledgers' method indexes). None of it changes between
/// the file checks of one run, so a caller that checks a package file by
/// file makes it once and hands it to each ([`check_against_in`]); without
/// it each check works them out where it needs them.
pub struct PackageFacts {
    pub(crate) results: nikaia_compiler::views::ResultPackage,
    pub(crate) check: nikaia_compiler::check_state::CheckPackage,
    pub(crate) keep: nikaia_compiler::keep::KeepContext,
    pub(crate) own_methods: nikaia_compiler::ty::MethodIndex,
    pub(crate) library_methods: nikaia_compiler::ty::MethodIndex,
}

impl PackageFacts {
    /// The facts of the package `units`, every file of it: each file checked
    /// against them must be one of `units`. `None` for a package of no file.
    /// A frame of its own, so that callgrind counts its one cost apart from
    /// the file checks (`docs/analysis-at-scale.md`).
    #[inline(never)]
    pub fn of(units: &[&Parsed], own: &Ledger, library: &Ledger) -> Option<PackageFacts> {
        let first = units.first()?;
        let views: Vec<_> = units.iter().map(|unit| parsed_view_of(unit)).collect();
        Some(PackageFacts {
            // From the ledgers alone: the names it is asked under are not read.
            results: crate::views::result_package(first, own, library),
            check: nikaia_compiler::check_program::check_program_package(&views),
            keep: crate::contracts::keep::beside(units),
            own_methods: nikaia_compiler::ty::method_index(own),
            library_methods: nikaia_compiler::ty::method_index(library),
        })
    }
}

/// [`check_against`] handed the package's facts, made once for all its files
/// (#2685); with `None` the check works them out itself, from `beside`.
#[allow(clippy::too_many_arguments)]
pub fn check_against_in<'a>(
    parsed: &'a Parsed,
    beside: &'a [&'a Parsed],
    own: &'a Ledger,
    library: &'a Ledger,
    modules: &BTreeSet<String>,
    newly: &'a Newly,
    reads: &'a Reads,
    package: Option<&PackageFacts>,
) -> Checked {
    let mut checked = walked(
        parsed, beside, own, library, modules, newly, reads, false, true, package, None,
    );
    // **The steps after the walk** (#4161): their order is
    // `project_check_finished`'s; they come before the dump, which writes
    // only a program the check accepted (#705).
    finish(parsed, beside, own, library, package, &mut checked);
    if beside.is_empty() && modules.is_empty() {
        dump_accepted(parsed, &checked);
    }
    checked
}

/// **Where the sweep of accepted programs collects them** (#705): the
/// directory `NIKAIA_DUMP_ACCEPTED` names, read once. Unset in every build
/// and every ordinary test run.
pub(crate) fn accepted_dump_dir() -> Option<&'static std::path::Path> {
    static DIR: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var_os("NIKAIA_DUMP_ACCEPTED")
            .filter(|dir| !dir.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

/// **A file the check accepted, written where the sweep reads it** (#705):
/// `<binary>-<hash>.nika`, the binary being the test that checked it and the
/// hash the source's (FNV-1a), so the same program checked twice is one file.
/// A file of a program of several is not written: it needs its project.
fn dump_accepted(parsed: &Parsed, checked: &Checked) {
    let (Some(dir), Some(source)) = (accepted_dump_dir(), parsed.dumped_source.as_deref()) else {
        return;
    };
    let binary = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_stem().map(|s| s.to_string_lossy().to_text()))
        .unwrap_or_default();
    // The name, cargo's hash trimmed, or none (`tools/check_glue.nika`).
    let Some(name) = nikaia_compiler::check_glue::check_accepted_dump_name(
        binary,
        source,
        parsed.package.is_some(),
        &checked.findings,
    ) else {
        return;
    };
    let path = dir.join(name);
    if !path.exists() {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(path, source);
    }
}

/// **The pass the ledger's inference reads**: the same walk, asked for what a
/// call resolves to and not for what a `comptime` comes to
/// ([ADR-321](../../docs/specification/adr/adr-321.md) D1). A value is computed
/// once, by the check that reports it, and compiled there; this pass has no
/// build-time directory to compile it in, and nothing it hands on reads one.
pub(crate) fn check_for_the_ledger<'a>(
    parsed: &'a Parsed,
    beside: &'a [&'a Parsed],
    own: &'a Ledger,
    library: &'a Ledger,
    reads: &'a Reads,
    // **The package's facts made once for all its units** (#2685, #3110):
    // without them each unit's walk reads every file beside it again.
    package: Option<&'a PackageFacts>,
) -> Checked {
    walked(
        parsed,
        beside,
        own,
        library,
        &BTreeSet::new(),
        &Newly::default(),
        reads,
        false,
        false,
        package,
        None,
    )
}

/// **Which types the program's other files called this unit's shape walks
/// with** ([ADR-304](../../docs/specification/adr/adr-304.md) D6).
///
/// A walk of `parsed` that stops as soon as the calls have been typed: nothing
/// past the item walk is read, so none of the separate passes below run and no
/// finding is kept. What comes back is one file's contribution to a question
/// about the whole program.
fn instantiations_in<'a>(
    parsed: &'a Parsed,
    beside: &'a [&'a Parsed],
    own: &'a Ledger,
    library: &'a Ledger,
    // **The same module names the asking unit was checked with**, because a
    // name this walk cannot resolve is a call whose argument it cannot type -
    // and an instantiation it misses is a copy nobody writes.
    modules: &BTreeSet<String>,
    reads: &'a Reads,
) -> BTreeMap<(String, String), Vec<FieldContract>> {
    walked(
        parsed,
        beside,
        own,
        library,
        modules,
        &Newly::new(),
        reads,
        true,
        true,
        None,
        None,
    )
    .facts
    .unrolled
}

/// The walk both entry points above share.
#[allow(clippy::too_many_arguments)]
fn walked<'a>(
    parsed: &'a Parsed,
    beside: &'a [&'a Parsed],
    own: &'a Ledger,
    library: &'a Ledger,
    modules: &BTreeSet<String>,
    newly: &'a Newly,
    reads: &'a Reads,
    harvesting: bool,
    computes: bool,
    // **The package's facts made once for all its files** (#2685), or `None`
    // where the walk works them out itself.
    package: Option<&'a PackageFacts>,
    // **`own`'s method index, where the caller holds it** (#4396) and has no
    // package facts.
    own_methods: Option<&'a MethodIndex>,
) -> Checked {
    let views: Vec<_> = beside.iter().map(|other| parsed_view_of(other)).collect();
    let here_at = beside
        .iter()
        .position(|other| std::ptr::eq(*other, parsed))
        .map_or(-1, |at| at as i64);
    let mut built = (None, None);
    let (own_methods, library_methods) =
        method_indexes(package, own_methods, own, library, &mut built);
    let here = parsed_view_of(parsed);
    // Each callee's declaration, indexed once for the file (#4452).
    let callees = nikaia_compiler::check_calls::check_callees(&here, &views);
    let world = CheckWorld {
        words: &parsed.interner,
        own,
        library,
        own_methods,
        library_methods,
        here,
        callees,
        parts_beside: nikaia_compiler::check_copies::check_parts_beside(&views, here_at),
        beside: views,
        here_at,
        fields_by_base: check_items::fields_by_base(own, library),
        newly_throws: newly.throws.clone(),
        keepers: newly.keepers.clone(),
        newly_keeps: newly
            .keeps
            .iter()
            .map(|(callee, all)| {
                let moved = all
                    .iter()
                    .map(|kept| (kept.param.clone(), kept.now, kept.ty.clone()))
                    .collect();
                (callee.clone(), moved)
            })
            .collect(),
        package: package.map(|facts| &facts.check),
        raw_sinks_warn: crate::contracts::raw_sinks_are_warn(),
        races: crate::contracts::program_races_table(),
    };
    let mut s = core::hollow();
    s.flow = CheckFlow::start(computes, harvesting);
    s.modules = modules.clone();
    let keys = crate::comptime_run::ProgramKeys::default();
    let mut checker = Checker {
        keys: &keys,
        parsed,
        beside,
        reads,
        here: beside.iter().position(|other| std::ptr::eq(*other, parsed)),
        world: &world,
        s: core::Baton::new(s),
        package,
    };
    // The walk from the seed to the settled findings (`check_walked.nika`).
    checker.nikaia(|state, world, host| {
        check_walked::check_walked_walk(state, world, host, host, harvesting, computes)
    });
    finished(checker)
}

/// **The ledgers' method indexes** (#4388): the package's, which it made once
/// for all its files, else built here into `built`, which the caller holds.
fn method_indexes<'a>(
    package: Option<&'a PackageFacts>,
    // `own`'s index where the caller holds it (#4396).
    given_own: Option<&'a MethodIndex>,
    own: &Ledger,
    library: &Ledger,
    built: &'a mut (Option<MethodIndex>, Option<MethodIndex>),
) -> (&'a MethodIndex, &'a MethodIndex) {
    match package {
        Some(facts) => (&facts.own_methods, &facts.library_methods),
        None => {
            let (built_own, built_library) = built;
            let own_methods = match given_own {
                Some(given) => given,
                None => built_own.insert(nikaia_compiler::ty::method_index(own)),
            };
            let library_methods = built_library.insert(nikaia_compiler::ty::method_index(library));
            (own_methods, library_methods)
        }
    }
}

/// What the walk found: the state's findings go into the table the emitter reads.
fn finished(checker: Checker<'_>) -> Checked {
    let state = checker.s.into_state();
    Checked {
        findings: state.findings,
        facts: state.facts,
        methods: state.methods,
        stored_code: state.stored_code,
    }
}

/// **The integer types a program writes** (Part I 2.2), as the type names
/// they are.
const INTEGERS: [&str; 5] = ["u8", "u32", "u64", "i32", "i64"];

/// **The lossless common type of two integer types** (`tools/check_widen.nika`).
pub fn common_integer(a: &str, b: &str) -> Option<&'static str> {
    check_widen::common_integer(a, b).map(|common| {
        INTEGERS
            .iter()
            .copied()
            .find(|n| *n == common)
            .unwrap_or("i64")
    })
}

/// The loops whose step can fail, for a caller that wants only those.
///
/// The emitter's entry point: it builds the ledgers a program is compiled
/// against and asks this, rather than carrying the checker's findings around.
pub fn fallible_loops(parsed: &Parsed) -> BTreeSet<i64> {
    fallible_loops_against(parsed, &Ledger::infer(parsed))
}

/// The same, against contracts the caller already has - which for a program of
/// several files is the **program's** ledger and not this file's (Part I, 9.1).
pub fn fallible_loops_against(parsed: &Parsed, own: &Ledger) -> BTreeSet<i64> {
    propagation_against(parsed, &[], own, &Ledger::empty(), &Reads::none()).fallible_loops
}

/// **What a `T::fields` loop was unrolled to, for the types actually used**
/// ([ADR-304](../../docs/specification/adr/adr-304.md) D9, built as
/// [ADR-304](../../docs/specification/adr/adr-304.md) D10's `--comptime`).
///
/// Every build-time system shares one readability problem: you cannot see what
/// a function becomes for a given type without unrolling it in your head. The
/// usual answer is to invent syntax; this project already has the other one,
/// and `--overlaps`, `--sharing`, `--tethers` and `--trust` are it. So this is
/// the **same information** [ADR-304](../../docs/specification/adr/adr-304.md)
/// D3's diagnostic carries, offered on demand instead of on failure.
///
/// **A function that walks a shape and was never called is printed too**, with
/// its own line. It is the one thing a reader could not otherwise find out: no
/// copy is emitted for it at all, so nothing in the generated file says it
/// exists.
///
/// The whole program at once, because an instantiation is a fact about a
/// **call** and a call may stand in a different file from the function it names.
pub fn unrolling_report(beside: &[&Parsed], own: &Ledger, reads: &Reads) -> String {
    // **Every unit and not just the first**, because the two halves of one
    // line may stand in three different files: the function is declared in
    // one, called from a second, and the report is asked for by a build that
    // has a third. A report built from one file would say *nothing calls it*
    // about a function called twice.
    let mut walks_fields: BTreeMap<String, String> = BTreeMap::new();
    let mut unrolled: BTreeMap<(String, String), Vec<FieldContract>> = BTreeMap::new();
    for parsed in beside {
        let found = propagation_against(parsed, beside, own, &Ledger::empty(), reads);
        walks_fields.extend(found.walks_fields);
        unrolled.extend(found.unrolled);
    }
    check_walked::check_walked_unrolling(&walks_fields, &unrolled)
}

/// Both halves of ADR-023 D8's propagation, against contracts the caller
/// already has.
pub fn propagation_against(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &Ledger,
    described: &Ledger,
    reads: &Reads,
) -> CheckFacts {
    propagation(parsed, beside, own, described, reads, true, None, None)
}

/// [`propagation_against`] handed `own`'s method index, which the emitter
/// made once for the file (#4396).
pub(crate) fn propagation_against_indexed(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &Ledger,
    described: &Ledger,
    reads: &Reads,
    own_methods: &MethodIndex,
) -> CheckFacts {
    propagation(
        parsed,
        beside,
        own,
        described,
        reads,
        true,
        None,
        Some(own_methods),
    )
}

/// [`propagation_against`] handed the package's facts, made once for all its
/// units against [`propagation_library`] (#2685, #3110).
pub fn propagation_against_in(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &Ledger,
    described: &Ledger,
    reads: &Reads,
    package: Option<&PackageFacts>,
) -> CheckFacts {
    propagation(parsed, beside, own, described, reads, true, package, None)
}

/// **The library a propagation walks against**: `std`'s, and the described
/// crates' boundary beside it, as the check that refused had it
/// (`project::Foreign::library`, `std` winning a collision): what a call into
/// `hyper_shim` keeps decides how its argument is written, and a walk that
/// could not resolve the callee lowered a literal it had been told to build
/// as text of its own (0.0.230, issue #155 before it).
pub fn propagation_library(described: &Ledger) -> Ledger {
    let mut library = crate::contracts::std_library();
    check_walked::check_walked_with_described(&mut library, described);
    library
}

/// **The same, with build-time values left alone**: for a caller that asks what
/// the program uses and not what it computes (`emit::Needs::of`).
pub(crate) fn propagation_leaving_values(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &Ledger,
    described: &Ledger,
    reads: &Reads,
    // `own`'s method index, which the emitter made once for the file (#4396).
    own_methods: &MethodIndex,
) -> CheckFacts {
    propagation(
        parsed,
        beside,
        own,
        described,
        reads,
        false,
        None,
        Some(own_methods),
    )
}

#[allow(clippy::too_many_arguments)]
fn propagation(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &Ledger,
    described: &Ledger,
    reads: &Reads,
    computes: bool,
    package: Option<&PackageFacts>,
    // `own`'s method index, where the caller holds it (#4396).
    own_methods: Option<&MethodIndex>,
) -> CheckFacts {
    let library = propagation_library(described);
    // **The same walk the refusal ran**, `beside` included: a `comptime` that
    // calls across a file boundary is answered by the checker, and what the
    // emitter writes is that answer. Handing it fewer files than the check had
    // would make the emitter refuse an item the checker accepted, which is the
    // two halves disagreeing about one program.
    // **And the same reads**, for the reason `beside` is here: a `comptime`
    // that reads a file is answered by the checker and what the emitter writes
    // is that answer, so a walk handed a different allowlist would refuse an
    // item the check accepted ([ADR-310](../../docs/specification/adr/adr-310.md)).
    let checked = walked(
        parsed,
        beside,
        own,
        &library,
        &BTreeSet::new(),
        &Newly::new(),
        reads,
        false,
        computes,
        package,
        own_methods,
    );
    checked.facts
}

impl From<Constant> for CheckConstant {
    fn from(c: Constant) -> CheckConstant {
        CheckConstant {
            value: c.value,
            beyond: c.beyond,
            pinned: c.pinned,
        }
    }
}

impl From<CheckConstant> for Constant {
    fn from(c: CheckConstant) -> Constant {
        Constant {
            value: c.value,
            beyond: c.beyond,
            pinned: c.pinned,
        }
    }
}

struct Checker<'a> {
    /// **The checker's state that is Nikaia** (`tools/check_state.nika`, #558).
    s: core::Baton,
    /// What it looks at and does not own: the names, and the two ledgers. A
    /// reference, so the moved code can be handed it while the checker is lent.
    world: &'a CheckWorld<'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a>,
    parsed: &'a Parsed,
    /// **The program's other files**, for the one question that needs a body
    /// rather than a contract — a `comptime` calling across a file boundary.
    ///
    /// Empty for a caller that has one file, which is every test and every
    /// `nikaia lower` outside a project. It carries `Parsed` and not just items,
    /// because each one owns the interner its symbols resolve in.
    beside: &'a [&'a Parsed],
    /// **What this build may read while it builds** (ADR-310), carried beside
    /// the files for the same reason: no ledger can say it.
    reads: &'a Reads,
    /// Where this file stands among `beside`, where it does.
    here: Option<usize>,
    /// The package's facts made once for all its files (#2685), if given.
    package: Option<&'a PackageFacts>,
    /// The program's digests, worked out once for all the file's `comptime`s
    /// (#4211): the files do not change while the file is checked.
    keys: &'a crate::comptime_run::ProgramKeys,
}

impl<'a> Checker<'a> {
    // --- the shape of a program ---------------------------------------------

    /// What the Nikaia half asks of the compiler (`tools/check_host.nika`).
    fn host(&self) -> host::Host<'a> {
        host::Host {
            parsed: self.parsed,
            beside: self.beside,
            here: self.here,
            reads: self.reads,
            own: self.world.own,
            library: self.world.library,
            own_methods: self.world.own_methods,
            library_methods: self.world.library_methods,
            package: self.package,
            keys: self.keys,
        }
    }

    // --- crossing a thread (ADR-005 §1 Group B, `NK25xx`) -------------------
    //
    // Two places a value the *program* wrote reaches another thread, and **the
    // verdict is no longer the same in both** (ADR-312 D6): each asks
    // `contracts::send` about its own destination, and the lock is the type the
    // two answers differ on. Everything else answers alike wherever it is going,
    // so the split costs one argument and changes nothing else.
    //
    // The rule the destination does **not** displace is ADR-303 D7's: a value may
    // cross a thread only if it may cross any thread. What ADR-312 separates is
    // *which* thread is being talked about - one of ours, or one a library we
    // cannot read may start - and each answer is the same at both settings of
    // `user-pool`, which is all Group B ever asked. `contracts::send` owns
    // the walk and the reason; these two own the span and the sentence.
    //
    // Both report on `MayNot` and say nothing on `Undecided`, which is
    // `contracts::send`'s module header: refusing what this compiler cannot
    // decide would reject correct programs, and an undecided crossing is not
    // accepted here - `rustc` still type-checks the emitted crate, and
    // ADR-005 D7's `E0277` translation reports that refusal against this same
    // `.nika` line.
    //
    // **A method call is not asked**, and the limit is worth naming: a foreign
    // Rust function is reached by a qualified path (`hyper_shim::serve`), which
    // is what a name-for-name lowering makes callable at all (ADR-grammar-lowering-v1 D2), so
    // the call form below is the one ADR-303 D7 is about. A method on a receiver
    // whose type no ledger describes would need the same question asked of its
    // arguments, and nothing in the corpus reaches it - ADR-288 D11's rule, that
    // an entry exists because a program asked for it.
}

/// **Whether this file declares a type by this name**
/// ([ADR-286](../../docs/specification/adr/adr-286.md) D31).
///
/// For the package's *other* files, which share one namespace with this one
/// (Part I 9.1). It reads the item tree rather than a ledger because a ledger
/// records what a type **promises**, and what is asked here is only that the
/// word was written down: a private `enum` a neighbouring file declares is a
/// head, whatever its contract says.
/// What the checker reads of a parsed file, borrowed (`tools/parsed_view.nika`).
pub(crate) fn parsed_view_of(parsed: &Parsed) -> ParsedView<'_, '_, '_, '_, '_, '_, '_, '_> {
    ParsedView {
        words: &parsed.interner,
        aliases: &parsed.aliases,
        items: &parsed.program.items,
        package: parsed.package.as_deref(),
        spans: &parsed.expr_spans,
        viewed_arms: &parsed.viewed_arms,
        given_pushes: &parsed.given_pushes,
        weights: &parsed.weights,
    }
}

/// The type several parts of a program own at once (Part I 6.2).
const SHARED: &str = "Shared";
/// Part I 6.3's lock, which shares the `Shared` hull's construction line
/// ([ADR-281](../../../docs/specification/adr/adr-281.md)).
const LOCKED: &str = "Locked";

/// The shared mutable type: a value several parts own at once and any of them may
/// change ([ADR-281](../../../docs/specification/adr/adr-281.md) D3).
///
/// It is a **name this module carries whole**. Only the emitter expands it to the
/// count around the lock, which is what keeps a spelling nobody wrote out of every
/// message about the language's most common type
/// ([ADR-281](../../../docs/specification/adr/adr-281.md) D1).
const SHARED_MUT: &str = "SharedMut";

/// The same three, as a list something outside this module can read
/// ([ADR-313](../../docs/specification/adr/adr-313.md) D6).
///
/// **They are reached with no `use`, so they are on Part I 1.3's list**, and a
/// list that says *there are no others* needs the compiler's own answer to
/// compare against. [ADR-313](../../docs/specification/adr/adr-313.md) D10 built
/// that comparison for every **function** `std` keys bare and a type escaped it,
/// because a type is keyed under its own name rather than under nothing.
///
/// This is the answer from the compiler's side rather than the ledger's, and it
/// is the right side: what makes these three names a program writes with no
/// import is that this file knows them by name.
pub const HULLS: [&str; 3] = [SHARED, SHARED_MUT, LOCKED];

/// The two doors that take **several** locks at once (ADR-281):
/// `tools/check_walked.nika`.
pub use nikaia_compiler::check_walked::CheckMultiLock as MultiLock;

/// **A `'…'` as the language below writes it** (ADR-320 D8): as written
/// where it is one scalar, and the one scalar NFC composes it to, as
/// `'\u{…}'`, where it is several - the checker has said `NK1213` there, and
/// refused (`NK1212`) every literal of several that composes to more than one.
pub fn char_literal(written: &str) -> String {
    nikaia_compiler::check_glue::check_char_literal(written)
}

pub fn value_node(expr: &Expr) -> i64 {
    crate::ast::id_of(expr) as i64
}

/// **`--asserts`** ([ADR-269](../../docs/specification/adr/adr-269.md) D7):
/// every `assert` of one file, by line, and how the compiler holds it: proved,
/// a precondition and how many calls check it, checked at run time and why, a
/// test's check, or refused (D6) - and how many of each, so that the number
/// checked at run time can be watched.
///
/// **Red and green only on a terminal**, and never where `NO_COLOR` is set
/// (Part III, `--asserts`): the caller decides and passes `colour`.
///
/// **Checked as the build checks it**: with the program's other files and
/// what the build may read and compile, so that a `comptime` a call computes
/// and a call run for a claim (ADR-359 D7, D11) answer here as they did there.
///
/// **With the preconditions derived from the callers** (ADR-prover-found-facts-v1 D14): the
/// `--bounds` walk over `package` (the package's other files) and
/// `through_loops` finds them, each listed with the calls that prove it.
#[allow(clippy::too_many_arguments)]
pub fn claims_report(
    parsed: &Parsed,
    source: &str,
    path: &str,
    beside: &[&Parsed],
    package: &[&Parsed],
    own: &Ledger,
    library: &Ledger,
    reads: &Reads,
    refuses: bool,
    colour: bool,
    through_loops: bool,
) -> String {
    let checked = check_against(
        parsed,
        beside,
        own,
        library,
        &BTreeSet::new(),
        &Newly::new(),
        reads,
    );
    let (derived, rules) = crate::bounds_report::derived(
        parsed,
        package,
        source,
        &checked,
        own,
        library,
        through_loops,
    );
    nikaia_compiler::check_facts::check_claims_report(
        &checked.facts.claims,
        source,
        path,
        &checked.facts.published,
        &derived,
        &rules,
        colour,
        refuses,
    )
}

/// **The steps after the walk, in `project_check_finished`'s order** (#4161):
/// the claims not proved (`NK1300`), the written `keep` marks and the `from`
/// of each result, over the walk's facts.
fn finish(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &Ledger,
    library: &Ledger,
    // The package's facts: its result sources and its method indexes (#4388).
    package: Option<&PackageFacts>,
    checked: &mut Checked,
) {
    let findings = std::mem::take(&mut checked.findings);
    let mut built = (None, None);
    let (own_methods, library_methods) = method_indexes(package, None, own, library, &mut built);
    let host = Finishing {
        parsed,
        beside,
        own,
        library,
        results: package.map(|facts| &facts.results),
        indexes: nikaia_compiler::keeps::KeepsIndexes {
            own: own_methods,
            library: library_methods,
        },
        facts: &checked.facts,
        methods: &checked.methods,
    };
    let finished = nikaia_compiler::project_check::project_check_finished(
        &host,
        findings,
        &checked.facts.claims,
    );
    checked.findings = finished;
}

/// What `project_check_finished` asks of the file and its walk.
struct Finishing<'a> {
    parsed: &'a Parsed,
    beside: &'a [&'a Parsed],
    own: &'a Ledger,
    library: &'a Ledger,
    results: Option<&'a nikaia_compiler::views::ResultPackage>,
    // The ledgers' method indexes, the package's where it made them (#4388).
    indexes: nikaia_compiler::keeps::KeepsIndexes<'a, 'a>,
    facts: &'a CheckFacts,
    methods: &'a BTreeMap<String, MethodCalls>,
}

impl nikaia_compiler::project_check::ProjectCheckFinishing for Finishing<'_> {
    /// `tools/check_keep_marks.nika`: the ledger `own` carries what the keep
    /// inference decided; this hands it the file and its neighbours.
    fn keep_marks(&self) -> Vec<Finding> {
        let view = parsed_view_of(self.parsed);
        let others: Vec<_> = self
            .beside
            .iter()
            .map(|other| parsed_view_of(other))
            .collect();
        nikaia_compiler::check_keep_marks::keep_marks_check(
            &view,
            &others,
            self.own,
            self.library,
            &self.indexes,
            self.methods,
            &mut |expr: &Expr| crate::emit::literal_expressions(self.parsed, expr),
            &self.facts.lambda_lent_code,
        )
    }

    /// The callee's body may be in any of the program's files.
    fn keep_mark_sites(&self, findings: &mut Vec<Finding>) {
        let here_at = self
            .beside
            .iter()
            .position(|other| std::ptr::eq(*other, self.parsed));
        let mut units: Vec<&Parsed> = Vec::new();
        if here_at.is_none() {
            units.push(self.parsed);
        }
        units.extend(self.beside.iter().copied());
        let views: Vec<_> = units.iter().map(|unit| parsed_view_of(unit)).collect();
        nikaia_compiler::check_keep_marks::keep_marks_sites(
            findings,
            &self.facts.kept_by_calls,
            &views,
            here_at.map_or(0, |at| at as i64),
            self.own,
            self.library,
            &self.indexes,
            self.methods,
            &crate::contracts::keeps::Host { units: &units },
        );
    }

    /// `tools/check_result_from.nika`.
    fn result_from(&self) -> Vec<Finding> {
        let view = parsed_view_of(self.parsed);
        let inferred = match self.results {
            Some(package) => crate::views::result_sources_inferred_in(
                self.parsed,
                self.own,
                self.library,
                package,
                &self.facts.let_types,
            ),
            None => crate::views::result_sources_inferred_in(
                self.parsed,
                self.own,
                self.library,
                &crate::views::result_package(self.parsed, self.own, self.library),
                &self.facts.let_types,
            ),
        };
        nikaia_compiler::check_result_from::result_from_check(&view, &inferred)
    }
}

/// In Nikaia (`tools/written.nika`, ADR-294, #125).
pub fn written(parsed: &Parsed, expr: &Expr) -> String {
    nikaia_compiler::written::written_expression(&parsed.interner, expr)
}
