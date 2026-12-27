#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/emit/mod.rs
//
// Stage 0 of the bootstrap compiler: Nikaia in, Rust out.
//
// The three things this file exists for are the three halves of the grammar
// protocol that the parser backend already implements and Nikaia could not yet
// reach (README, "Bootstrap Compiler"):
//
//   * `grammar Name { rule ... }`  ->  `grammar! { grammar Name { ... } }`
//   * `@frame(boundary: "\n")`     ->  `#[frame(boundary = "\n")]`
//   * `Name.rule(input)`            ->  the generated `par_fold` driver, with
//                                      the `Parallelism` the build asks for
//
// What it is *not* is a type checker. The lowering is syntactic: every action
// block, every `init`/`step`/`merge` and every function body is emitted as
// written. Where Nikaia and Rust disagree about what a name means - a `&mut
// self` method used as a monoid's merge, `std::fs` - the emitted program says
// so by not compiling, rather than this file guessing. That is deliberate:
// guessing a receiver would be a semantic decision made in a printer.
//
// It emits a [`SourceMap`] alongside the code, because a transpiler that only
// emits code can only be told about errors in a file nobody wrote (ADR-300).

use std::collections::{HashMap, HashSet};

use anyhow::Result;

mod host;
pub(crate) mod seeds;
pub mod template;
use winnow_grammar::Symbol;

use crate::assets::Reads;
use crate::ast::{Expr, Span, Type};
use crate::parser::Parsed;
use crate::refused;

/// The machine a program is built for (ADR-037 D1), and the build switches:
/// `tools/emit_build.nika`. The default target is the machine the compiler
/// runs on, [`host_target`], a value of the compiler's own build, so it stays
/// here ([`default_target`]).
pub use nikaia_compiler::emit_build::Target;

/// **The machine this compiler is running on**: `host.nika`, which reads
/// the triple `build.rs` fixed through `build_env` (ADR-host-primitives-v1
/// D1). `None` only for a triple Rust's target list does not know.
pub fn host_target() -> Option<Target> {
    crate::host::host_target()
}

/// The target a build without `--target` is for: the host, or `x86_64-linux`
/// on a machine Rust's target list does not know.
pub fn default_target() -> Target {
    host_target().unwrap_or(Target::X86_64Linux)
}

/// Whether the program carries the re-entrancy check: `tools/emit_build.nika`.
pub use nikaia_compiler::emit_build::ReentrancyCheck;
/// Whether the program keeps a view of its tasks: `emit_build.nika`.
pub use nikaia_compiler::emit_build::TaskView;

/// The build switches together (ADR-037, [ADR-281](../../docs/specification/adr/adr-281.md) D36).
///
/// One value rather than three parameters: a fourth switch is then a field, not
/// a change at every call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Build {
    pub target: Target,
    pub reentrancy_check: ReentrancyCheck,
    /// `[build] task-view` ([ADR-tasks-view-v1](../../docs/specification/adr/adr-tasks-view-v1.md)
    /// D1): the place before each pause, the task records and the handler.
    pub task_view: TaskView,
    /// `--checks=proven-bounds-checks:remove`
    /// ([ADR-prover-checks-v2](../../../../docs/specification/adr/adr-prover-checks-v2.md) D1): how hard the
    /// compiler works to prove an index inside. Nothing a program means
    /// depends on it.
    pub bounds: crate::bounds::BoundsChecks,
    /// `--checks=proven-overflow-checks:remove`
    /// ([ADR-prover-checks-v2](../../../../docs/specification/adr/adr-prover-checks-v2.md) D6).
    pub overflow: crate::bounds::OverflowChecks,
    /// `--optimization=skip-free-at-exit:on`
    /// ([ADR-348](../../docs/specification/adr/adr-348.md) D1): what `main`
    /// still holds at its end is not freed.
    pub skip_free_at_exit: bool,
    /// **The unit is the program's own crate** and writes the allocator that
    /// counts each task's heap (ADR-327 D9). A package lowered as another
    /// member's dependency does not: a program test links it, and a binary
    /// takes one allocator.
    pub counts_heap: bool,
    /// **A check a loop leaves open is asked once more through the loop's
    /// invariant** ([ADR-prover-loops-v1](../../docs/specification/adr/adr-prover-loops-v1.md) D10),
    /// in every build (D14): `true` wherever a build is made. It changes what
    /// is proved, never what a program means.
    pub prove_through_loops: bool,
    /// **Code run while the program is built counts its steps**
    /// ([ADR-321](../../docs/specification/adr/adr-321.md) D7): every function
    /// it enters and every turn of a loop, against the budget
    /// `nikaia_std::build_time` holds. Set for a `comptime`'s program and
    /// nothing else.
    pub counts_steps: bool,
    /// **The lowering is asked what the program uses, not what it computes**:
    /// its check leaves every `comptime` and default alone. Set by
    /// [`Needs::of`], whose answer no build-time value changes, and which would
    /// otherwise compute each one a second time.
    pub leaves_values: bool,
    /// **A library C calls** (`artifact = "c-library"`,
    /// [ADR-284](../../docs/specification/adr/adr-284.md) D1, D2): its entry
    /// points may be called from two of the caller's threads at once, on any
    /// target, so a `Shared` keeps the count the analysis
    /// gives it - the atomic floor at a public signature or field, the plain
    /// one only where nothing crosses (#113).
    pub called_from_c: bool,
    /// **The path of the lowered package's root** (#1447): `crate` for a
    /// crate whose root it is, `crate::<native>` where `[rust-library] root`
    /// splices it under a hand-written root (ADR-rust-boundary-1 D23). A generated error
    /// sum is written below it.
    pub crate_root: &'static str,
    /// **A package offered to Rust** (`artifact = "rust-library"`,
    /// [ADR-393](../../docs/specification/adr/adr-393.md) D1): a Rust crate
    /// calls its `pub` functions, so the error sums they fail with are `pub`
    /// too (#1447).
    pub offered_to_rust: bool,
    /// **Every item `pub`** ([ADR-403](../../docs/specification/adr/adr-403.md)
    /// D4): the package as it is lowered for its own `tests/` programs, a
    /// build of its own, so they reach its private names. Every other build
    /// keeps the package private.
    pub every_item_public: bool,
    /// **`--kani`** (#2721): the crate `cargo kani` checks, its proved
    /// functions harnessed. Off, the lowering is the plain one.
    pub kani: bool,
}

impl Default for Build {
    fn default() -> Build {
        Build {
            target: default_target(),
            reentrancy_check: ReentrancyCheck::Yes,
            task_view: TaskView::No,
            bounds: crate::bounds::BoundsChecks::Kept,
            overflow: crate::bounds::OverflowChecks::Kept,
            skip_free_at_exit: false,
            counts_heap: true,
            prove_through_loops: true,
            counts_steps: false,
            leaves_values: false,
            called_from_c: false,
            crate_root: "crate",
            offered_to_rust: false,
            every_item_public: false,
            kani: false,
        }
    }
}

/// A build switch's refusal from `tools/emit_build.nika`, in the words it gave.
fn switch(thrown: nikaia_std::error::Thrown<nikaia_compiler::Refused>) -> anyhow::Error {
    refused!("{thrown}")
}

impl Build {
    pub fn parse(target: &str, reentrancy_check: &str) -> Result<Build> {
        Ok(Build {
            target: Target::parse(target).map_err(switch)?,
            reentrancy_check: ReentrancyCheck::parse(reentrancy_check).map_err(switch)?,
            task_view: TaskView::No,
            bounds: crate::bounds::BoundsChecks::Kept,
            overflow: crate::bounds::OverflowChecks::Kept,
            skip_free_at_exit: false,
            counts_heap: true,
            prove_through_loops: true,
            counts_steps: false,
            leaves_values: false,
            called_from_c: false,
            crate_root: "crate",
            offered_to_rust: false,
            every_item_public: false,
            kani: false,
        })
    }

    /// Whether a value may cross a thread the program's own code did not
    /// start: one of its tasks on a target with threads, where a pool may run
    /// it (ADR-threads-v3 D1, D2), or a caller's thread for a library C calls.
    pub fn crossings_are_possible(self) -> bool {
        self.target.has_threads() || self.called_from_c
    }

    /// How the generated driver is asked to cut the input.
    fn parallelism(self) -> String {
        nikaia_compiler::emit_build::emit_build_parallelism(self.target.has_threads())
    }

    /// **May two pieces of the program's own code run at the same time?**
    /// (ADR-037 D2, ADR-threads-v3 D1.)
    ///
    /// Yes wherever the target has threads: a program is built once, and how
    /// many threads run its code is `user-pool`, read when it starts (D2). A
    /// target without threads runs one worker (D7): `rayon::join` does not
    /// link on `wasm32-unknown` (Part III 15.3).
    ///
    /// **Not the same question as [`Build::overlaps_operations`]**, and the
    /// whole of ADR-292 D6 is that difference: two operations in flight at
    /// once carry no code the program wrote.
    pub fn overlaps_user_code(self) -> bool {
        self.target.has_threads()
    }

    /// **May two operations be in flight at the same time?** (ADR-292 D6.)
    ///
    /// True at every `user-pool`, because the vehicle it
    /// gates carries no code the program wrote: two reads handed to the
    /// runtime are two operations the kernel performs while the program is
    /// suspended at both of them, and `std` is what waits. Nothing of the
    /// user's is in flight twice, so ADR-037 D2's promise is untouched - and
    /// `nikaia_std::rt` keeps it by construction rather than by convention,
    /// since an I/O worker's inbox takes operations and no variant of one can
    /// carry a closure (ADR-303).
    ///
    /// What it asks of the build is therefore only whether `std`'s runtime is
    /// there at all. `user-pool` has no say in it; the *target* does.
    pub fn overlaps_operations(self) -> bool {
        self.target.has_runtime()
    }
}

/// How a view's lifetime is spelled here. The source never says either way
/// (ADR-tether-v1); the position does.
use nikaia_compiler::emit_kinds::EmitLifetimes as Lifetimes;

// --- The output, and the way back ---

/// What the lowering produces: the Rust, and where each part of it came from.
#[derive(Debug, Clone)]
pub struct Lowered {
    pub rust: String,
    pub map: SourceMap,
    /// What the prover publishes of each function's contract, for the ledger
    /// ([ADR-269](../../../docs/specification/adr/adr-269.md) D18).
    pub published: std::collections::BTreeMap<String, crate::prove::Published>,
}

/// Emitted byte range -> the `.nika` span that produced it.
///
/// This is the whole answer to "the error points at a line nobody wrote": the
/// compiler that consumes the emitted Rust reports offsets into it, and every
/// one of them can be traded back for a place in the source the user has open.
#[derive(Debug, Clone, Default)]
pub struct SourceMap {
    /// Innermost first (`tools/emit_out.nika`): a lookup returns the first
    /// range that contains the offset. A single-file program has one unit,
    /// and it is 0.
    entries: Vec<nikaia_compiler::emit_out::EmitMapEntry>,
    /// The checks written at `proven-*-checks:keep`, by byte
    /// ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md)
    /// D14): handed through to the table of sites.
    checks: Vec<nikaia_compiler::emit_out::EmitCheck>,
}

impl SourceMap {
    /// The narrowest source span whose emitted text covers `offset`, and the
    /// file it is in.
    pub fn locate(&self, offset: usize) -> Option<(usize, Span)> {
        nikaia_compiler::emit_out::emit_out_locate(&self.entries, offset as i64)
            .map(|e| (e.unit as usize, e.source))
    }

    /// The narrowest source span whose emitted text covers `offset`.
    pub fn source_span(&self, offset: usize) -> Option<Span> {
        self.locate(offset).map(|(_, span)| span)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// **Its places as text, for the build cache** (#3756): one line per
    /// range, `start end source-start source-end unit`, so a build the cache
    /// answers can still place the backend's messages without lowering the
    /// program again ([`SourceMap::from_text`]). The checks are not kept:
    /// only a lowering writes their table.
    pub fn to_text(&self) -> std::string::String {
        use std::fmt::Write as _;
        let mut out = std::string::String::new();
        for e in &self.entries {
            let _ = writeln!(
                out,
                "{} {} {} {} {}",
                e.start, e.end, e.source.start, e.source.end, e.unit
            );
        }
        out
    }

    /// [`SourceMap::to_text`] read back; `None` where a line is not one.
    pub fn from_text(text: &str) -> Option<SourceMap> {
        let mut entries = Vec::new();
        for line in text.lines() {
            let mut n = line.split(' ');
            let mut next = || n.next()?.parse::<i64>().ok();
            let (start, end, from, to, unit) = (next()?, next()?, next()?, next()?, next()?);
            entries.push(nikaia_compiler::emit_out::EmitMapEntry {
                start,
                end,
                source: Span {
                    start: u32::try_from(from).ok()?,
                    end: u32::try_from(to).ok()?,
                },
                unit,
            });
        }
        Some(SourceMap {
            entries: entries.into_iter().collect(),
            checks: Default::default(),
        })
    }

    /// This map, as it reads once its module's text has been placed `by` bytes
    /// into a larger file - and tagged with which file it came from
    /// (`emit_out_placed`).
    pub fn placed(mut self, by: usize, unit: usize) -> SourceMap {
        nikaia_compiler::emit_out::emit_out_placed(&mut self.entries, by as i64, unit as i64);
        nikaia_compiler::emit_out::emit_out_checks_placed(&mut self.checks, by as i64);
        self
    }

    /// Its ranges and checks, for `modules_emit_reading` to place (#4160).
    pub fn into_parts(
        self,
    ) -> (
        Vec<nikaia_compiler::emit_out::EmitMapEntry>,
        Vec<nikaia_compiler::emit_out::EmitCheck>,
    ) {
        (self.entries, self.checks)
    }

    /// A map of ranges and checks already placed in their file.
    pub fn from_parts(
        entries: Vec<nikaia_compiler::emit_out::EmitMapEntry>,
        checks: Vec<nikaia_compiler::emit_out::EmitCheck>,
    ) -> SourceMap {
        SourceMap { entries, checks }
    }

    /// Take everything `other` holds, which is already placed.
    pub fn extend(&mut self, other: SourceMap) {
        self.entries.extend(other.entries);
        self.checks.extend(other.checks);
    }

    /// The checks written at `off`, in the order the emitter wrote them.
    pub fn checks(&self) -> &[nikaia_compiler::emit_out::EmitCheck] {
        &self.checks
    }

    /// Every entry as `(generated start, source start, unit)`, in the order the
    /// emitter recorded them - which is outermost first for any one place.
    ///
    /// For the abort table (`emit_needs_abort_table`), which needs all of
    /// them rather than a lookup.
    pub fn rows(&self) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        self.entries
            .iter()
            .map(|e| (e.start as usize, e.source.at(), e.unit as usize))
    }
}

/// The emitted text under construction, and the map being built with it
/// (`tools/emit_out.nika`).
type Out = nikaia_compiler::emit_out::EmitOut;

pub fn emit_program(parsed: &Parsed, build: Build) -> Result<Lowered> {
    let trust = crate::trust::trust_analyse(parsed, std_ledger());
    emit_alone(
        parsed,
        build,
        trust.provenance,
        &Reads::none().building_nowhere(),
    )
}

/// The same, for a program of more files than `parsed`: `beside` are all of
/// its package's, and `contracts` the ledger over them and the packages they
/// call, so a call out of the file is written as its entry says (#5013).
pub fn emit_program_beside(
    parsed: &Parsed,
    beside: &[&Parsed],
    build: Build,
    contracts: &std::sync::Arc<crate::contracts::Ledger>,
) -> Result<Lowered> {
    let trust = crate::trust::trust_analyse(parsed, std_ledger());
    Emitter::with_contracts(
        parsed,
        beside,
        build,
        trust.provenance,
        contracts,
        &std::sync::Arc::new(crate::contracts::Ledger::blank()),
        &Reads::none().building_nowhere(),
        None,
        PackageTables::default(),
    )
    .program()
}

/// What [`emit_program`] does, handed the ledger of `parsed` and its checked unit, both of
/// the ledger's pass over this one file against `std` that the caller already
/// ran (`crate::contracts::infer_package_checked`): neither is inferred again (#2150).
/// What [`emit_program`] does, with the two passes it runs left out.
pub fn emit_program_inferred(
    parsed: &Parsed,
    build: Build,
    own: crate::contracts::Ledger,
    checked: &[crate::check::Checked],
) -> Result<Lowered> {
    let trust = crate::trust::trust_analyse_checked(parsed, std_ledger(), checked);
    Emitter::with_contracts(
        parsed,
        &[],
        build,
        trust.provenance,
        &std::sync::Arc::new(own),
        &std::sync::Arc::new(crate::contracts::Ledger::blank()),
        &Reads::none().building_nowhere(),
        None,
        PackageTables::default(),
    )
    .program()
}

/// The same, told what this build may read while it builds
/// ([ADR-310](../../docs/specification/adr/adr-310.md)).
///
/// **A second entry point rather than a field on [`Build`]**, for the reason
/// `beside` is a parameter: `Build` is the machine and the switches, copied
/// freely, and what a build may read is a fact about the *invocation* with a
/// lifetime on it. Every caller that has nothing to say passes
/// [`assets::Reads::none`], which is D1.
pub fn emit_program_reading(parsed: &Parsed, build: Build, reads: &Reads) -> Result<Lowered> {
    // **A default is compiled where a `comptime` is** (ADR-321 D1): the ledger
    // this lowering infers records it from the same build-time directory.
    crate::comptime_run::defaults_compiled_in(reads.build_time_dir().place(), || {
        let trust = crate::trust::trust_analyse(parsed, std_ledger());
        emit_alone(parsed, build, trust.provenance, reads)
    })
}

/// The same, with the provenance already decided.
///
/// The CLI analyses once and prints the answer under `--trust`; this is what it
/// hands back in so the emitted code and the explanation cannot disagree.
pub fn emit_program_with_trust(
    parsed: &Parsed,
    build: Build,
    provenance: crate::contracts::Provenance,
) -> Result<Lowered> {
    emit_alone(parsed, build, provenance, &Reads::none().building_nowhere())
}

/// One file against no other, its ledger inferred here.
///
/// A lowering handed no reads is one a run makes of its own sub-program, which
/// computes nothing itself: a place there would run its option defaults again
/// from inside that run (#2153), so its callers pass `building_nowhere`.
fn emit_alone(
    parsed: &Parsed,
    build: Build,
    provenance: crate::contracts::Provenance,
    reads: &Reads,
) -> Result<Lowered> {
    let own = std::sync::Arc::new(crate::contracts::infer(parsed));
    Emitter::with_contracts(
        parsed,
        &[],
        build,
        provenance,
        &own,
        &std::sync::Arc::new(crate::contracts::Ledger::blank()),
        reads,
        None,
        PackageTables::default(),
    )
    .program()
}

/// The same, for a module that reads Rust it was handed described: a tool of
/// `nikaia-std`'s, whose tree names are `winnow_grammar::Symbol`s
/// ([ADR-294](../../docs/specification/adr/adr-294.md) D9.3).
pub fn emit_std_against(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &std::sync::Arc<crate::contracts::Ledger>,
    described: &std::sync::Arc<crate::contracts::Ledger>,
) -> Result<Lowered> {
    // Named rather than defaulted: the default is the machine this runs on,
    // and the committed text must not depend on where it was lowered.
    let build = Build {
        target: Target::X86_64Linux,
        // **The D26 default** ([ADR-prover-checks-v2](../../../../docs/specification/adr/adr-prover-checks-v2.md) D12).
        bounds: crate::bounds::BoundsChecks::Removed,
        overflow: crate::bounds::OverflowChecks::Removed,
        ..Build::default()
    };
    let mut library = std_ledger().clone();
    library.types.extend(described.types.clone());
    library.functions.extend(described.functions.clone());
    let package: Vec<&Parsed> = std::iter::once(parsed)
        .chain(beside.iter().copied())
        .collect();
    let trust = crate::trust::trust_analyse_package(&package, &library);
    Emitter::with_contracts(
        parsed,
        beside,
        build,
        trust.provenance,
        own,
        described,
        &Reads::none(),
        None,
        PackageTables::default(),
    )
    .for_std()
    .program()
}

/// The same at a given build, for the test that holds the package to lowering
/// the same at every `user-pool` (ADR-002 D4).
#[allow(clippy::too_many_arguments)]
pub fn emit_std_items_against_at(
    parsed: &Parsed,
    beside: &[&Parsed],
    own: &std::sync::Arc<crate::contracts::Ledger>,
    described: &std::sync::Arc<crate::contracts::Ledger>,
    build: Build,
    provenance: crate::contracts::Provenance,
    // **The facts of the check that already ran on this file**, when it ran
    // exactly as the emitter's own would (`check::propagation_against`: the
    // same `beside`, `own`, library, no modules, nothing newly, no reads), so
    // the checker walks the file once and not twice. `None` runs it here.
    checked: Option<crate::check::CheckFacts>,
    tables: PackageTables<'_>,
) -> Result<Lowered> {
    Emitter::with_contracts(
        parsed,
        beside,
        build,
        provenance,
        own,
        described,
        &Reads::none(),
        checked,
        tables,
    )
    .for_std()
    .items_only()
}

/// The same, saying whether these items are the crate root's.
///
/// Only the crate root may carry the `fn main` Rust runs, and ADR-303 D4 makes
/// that one generated function rather than the program's own - so a module is
/// emitted with `false` and a `main` in it stays as written.
#[allow(clippy::too_many_arguments)]
pub fn emit_module_body_at(
    parsed: &Parsed,
    // **The program's other files**, for the one thing the emitter asks the
    // checker that needs a body: what a `comptime` came to. See
    // `check::propagation_against`.
    beside: &[&Parsed],
    build: Build,
    provenance: crate::contracts::Provenance,
    contracts: &std::sync::Arc<crate::contracts::Ledger>,
    // **The described crates' boundary** (ADR-rust-boundary-1 D20), for whether a call into
    // one can fail. Empty where the program declares none.
    described: &std::sync::Arc<crate::contracts::Ledger>,
    entry: bool,
    // **And what it may read**, for the same reason one line up: the check the
    // emitter runs has to be the check that refused, or the two halves
    // disagree about one program ([ADR-310](../../docs/specification/adr/adr-310.md)).
    reads: &Reads,
    // The facts of a check already run as `check::propagation_against` would
    // run it, or `None` for the emitter to run it.
    checked: Option<crate::check::CheckFacts>,
    // **The calls whose path from outside is checked where they run**
    // (ADR-raw-sinks-1 D7), by the id of the root the call writes, opened
    // as `Dir(".")` instead: what the check let through under
    // `raw-sinks = "warn"`.
    raw_path_checks: std::collections::BTreeMap<i64, i64>,
    // Over `parsed` and `beside`, which are the whole program.
    tables: PackageTables<'_>,
) -> Result<Lowered> {
    let mut emitter = Emitter::with_contracts(
        parsed, beside, build, provenance, contracts, described, reads, checked, tables,
    )
    .for_entry(entry);
    emitter.s.raw_path_checks = raw_path_checks;
    emitter.items_only()
}

/// **The names a call must not hand a fast map to** (ADR-010 D9, barriers):
/// the methods of a trait that hold a map in their signature, the `pub`
/// functions that hand a map on to one, and the functions of described Rust
/// crates that take one. A program that calls one is no more trusted than the
/// keyed hash, because the map arrives there with std's hasher.
pub fn barrier_names(
    units: &[&Parsed],
    described: &crate::contracts::Ledger,
) -> std::collections::BTreeSet<String> {
    seeds_of(units, described).barrier_names()
}

/// The map seeds of `units`, with the functions of the described crates.
pub fn seeds_of(units: &[&Parsed], described: &crate::contracts::Ledger) -> seeds::Seeds {
    seeds::Seeds::read_with(
        units,
        &nikaia_compiler::emit_tables::emit_tables_described_maps(described),
    )
}

/// What a program's preamble has to say, over all of its files
/// (`tools/emit_needs.nika`).
pub use nikaia_compiler::emit_needs::EmitNeeds as Needs;

/// What one file needs, read off its items with no emitter built (#727).
pub fn needs_of(parsed: &Parsed) -> Needs {
    // No ledger of its own: what a file needs is read off its items.
    let own_methods = nikaia_compiler::ty::MethodIndex {
        keys: Default::default(),
    };
    Needs::of(&EmitWorld {
        words: &parsed.interner,
        aliases: &parsed.aliases,
        items: &parsed.program.items,
        library: std_ledger(),
        own_methods: &own_methods,
        library_methods: std_methods(),
        weights: &parsed.weights,
        spans: &parsed.expr_spans,
        origin: &parsed.origin,
    })
}

/// `std`'s shipped contracts, parsed once.
///
/// A malformed ledger is a bug in this repository rather than in a user's
/// program, and the tests read the same file - so failing to parse it here
/// means treating the input as untrusted, which is the safe direction
/// (ADR-010 D1) and never a silent upgrade.
pub(crate) fn std_ledger() -> &'static crate::contracts::Ledger {
    crate::contracts::std_ledger()
}

/// **[`std_ledger`]'s functions by a method's name, made once** (#4388): the
/// emitter's library is that one ledger, which never changes.
pub(crate) fn std_methods() -> &'static nikaia_compiler::ty::MethodIndex {
    static METHODS: std::sync::OnceLock<nikaia_compiler::ty::MethodIndex> =
        std::sync::OnceLock::new();
    METHODS.get_or_init(|| nikaia_compiler::ty::method_index(std_ledger()))
}

/// The words the **language below** reserves.
///
/// Most of them this language does not reserve. Four it does - `ref`, `trait`,
/// `extern` and `unsafe` - and they stay because a reserved word is still a name
/// after `.` and `::` ([ADR-298](../../../docs/specification/adr/adr-298.md)
/// D3): a member called `ref` that a library declares is written `x.r#ref`
/// below. `tests/reserved_below.rs` holds all four to the escape.
///
/// Measured rather than copied out of a reference, and measured **twice**: the
/// first sweep read `rustc`'s *"found keyword"* at a `let` and came back with
/// twenty-four, missing `crate`, `super` and `box` because those three fail
/// there with a different message each (`E0532`, `E0433`, *"expected pattern"*).
/// The sweep in `tests/reserved_below.rs` compiles every word in every position
/// instead, which is what found them.
///
/// `gen` is in since the emitted code is Edition 2024, which reserves it
/// (ADR-305). `union` is deliberately **absent**: Rust takes it as an
/// identifier, so escaping it would be a change nothing asked for.
///
/// `crate`, `super`, `self` and `Self` are absent for the opposite reason —
/// **Rust forbids a raw identifier for exactly those four**, so there is no
/// escape to write. They are refused instead (`NK1128`, and `NK1119` for
/// `self`), which is [ADR-298](../../../docs/specification/adr/adr-298.md) D11.
/// A source name, written so the language below can read it.
///
/// **This is [ADR-grammar-lowering-v1](../../../../docs/specification/adr/adr-grammar-lowering-v1.md) D2 paying one
/// of its bills.** The emitter writes a name for a name and resolves nothing, so
/// a Nikaia name that Rust happens to spell as a keyword went out verbatim and
/// `rustc` answered *"expected identifier, found keyword `type`"* about a file
/// nobody wrote, with *"escape `type` to use it as an identifier"* as the help —
/// advice that means nothing in this language
/// ([Part III C.1](../../../docs/specification/30-nikaia-tooling.md)).
///
/// **Escaped rather than reserved**, which is
/// [ADR-298](../../../docs/specification/adr/adr-298.md) D9: reserving these
/// words in Nikaia would let the backend decide what this language's vocabulary
/// is, and `type` is the field name of every tagged record anybody has ever
/// written.
///
/// **`const` and `loop` joined the list when they left Nikaia's own**
/// ([ADR-298](../../../docs/specification/adr/adr-298.md) D6), which is that
/// record's *answered as it is for `type`*: they were not here before because a
/// Nikaia name could not be one of them, and now it can. `macro` was already
/// here, and `quote` is a keyword in neither language. The three the backend
/// cannot escape at all — `crate`, `super` and `Self` — are `NK1128`'s and not
/// this list's.
///
/// Borrowed where nothing changes, which is every name in every program written
/// today.
pub fn escaped(name: &str) -> std::borrow::Cow<'_, str> {
    match nikaia_compiler::emit_misc::is_reserved(name) {
        true => std::borrow::Cow::Owned(std::format!("r#{name}")),
        false => std::borrow::Cow::Borrowed(name),
    }
}

use nikaia_compiler::emit_state::{EmitState, EmitWalk, EmitWorld};

struct Emitter<'p> {
    parsed: &'p Parsed,
    build: Build,
    /// ADR-292: whether two statements that meet on nothing may overlap.
    /// The same, by method name alone, for the places where the receiver's type
    /// is not written down. `None` marks a name two impls disagree about - and
    /// an ambiguous name is left alone rather than resolved by preference.
    /// What is worked out before the first line is written
    /// (`tools/emit_state.nika`).
    s: EmitState,
    /// The places the walk writes to as it goes, borrowed briefly and never
    /// across a call back into the emitter.
    /// The walk is a baton (`host.rs`): `None` while it is out on a crossing.
    w: std::cell::RefCell<Option<EmitWalk>>,
    /// An error raised by Rust code under a crossing (`host.rs`).
    failed: std::cell::RefCell<Option<anyhow::Error>>,
    /// `own_contracts`' functions by a method's name, the package's where it
    /// made them once (#4388): what [`Emitter::world`] lends the walk.
    own_methods: std::borrow::Cow<'p, nikaia_compiler::ty::MethodIndex>,
    /// **Which `pub` items hold map positions** (ADR-010 D9): read from every
    /// file of the build, so a program knows the hidden parameters of the
    /// library types it names.
    seeds: seeds::Seeds,
    /// **What a give-up lowers to** (ADR-views-v5 D9, `view_changes`): an
    /// assignment that becomes a binding of its own, and the `let`s that need
    /// no `mut` because of it.
    give_ups: crate::view_changes::GiveUps,
    /// **The counters `bounds::proven` already found never negative**, by
    /// where the body stands (`bounds::body_key`, `Proven::nonnegative_locals`).
    nonnegative_bodies: HashMap<crate::bounds::BodyKey, HashSet<String>>,
    /// **Which checks there are and which are proved**, for the order a
    /// block's statements are written in (ADR-379).
    order_proofs: nikaia_compiler::emit_order::EmitOrderProofs,
    /// **The program's `main`'s parameters as its definition wrote them**,
    /// `name: type`, for the entry that reads the words into them
    /// ([ADR-cli-v1](../../docs/specification/adr/adr-cli-v1.md) D1).
    main_params: std::cell::RefCell<Vec<String>>,
}

/// **The oldest Rust a Nikaia installation works with**
/// ([ADR-305](../../docs/specification/adr/adr-305.md)).
///
/// **Measured, not derived**: the whole test suite - the compiler, `std`, and
/// every program the tests emit and compile - passes on this version, and CI
/// runs it there. It is the highest of what each part needs: the emitted code
/// writes `impl AsyncFn` and `async` closures (1.85), `std` uses
/// `NonNull::map_addr` (1.84) and its tests `io::pipe` (1.87), the
/// compiler's dependencies ask for 1.88, and the compiler's lowered code
/// needs 1.96: before it, rustc infers `proven::read(&list, i)`'s element
/// type from the expected `&str` and refuses `&List<Text>` (measured by hand
/// on 2026-12-18, while CI's floor job is off; 1.95.0 fails, #4050).
///
/// Every generated `Cargo.toml` carries it, and the build compares
/// `rustc --version` against it before handing anything to `cargo` - because
/// Cargo's own *package requires rustc 1.96 or newer* is a message about a
/// generated file, which [Part III C.1](../../docs/specification/30-nikaia-tooling.md)
/// forbids.
///
/// **It is a different fact from the channel.** `rust-toolchain.toml` names
/// that and stays the only place that does
/// ([ADR-001](../../docs/specification/adr/adr-001.md) D1). It rises by a
/// record and a measurement, never silently: `scripts/check-floor.sh` reads it
/// from here and runs the suite on it.
pub const RUST_FLOOR: &str = "1.96";

/// **What every file of a package is emitted with alike** (#727): each part
/// is made once by who emits the package, or `None` where the emitter makes
/// it for the one file.
#[derive(Clone, Copy, Default)]
pub struct PackageTables<'p> {
    /// The call graphs (`emit_contracts_package_graphs`, #1279).
    pub graphs: Option<&'p nikaia_compiler::emit_contracts::EmitReachGraphs>,
    /// The map seeds, read over all the files (#4164): they name the
    /// package's `pub` items, nothing of one file's own.
    pub seeds: Option<&'p seeds::Seeds>,
    /// The index of the package ledger's methods (#4388).
    pub own_methods: Option<&'p nikaia_compiler::ty::MethodIndex>,
    /// What a file's stored views are read against (#2685).
    pub results: Option<&'p nikaia_compiler::views::ResultPackage>,
    /// The `Shared` slots the package's files agree on (`sharing_outside`,
    /// #5602).
    pub sharing: Option<&'p std::collections::BTreeSet<String>>,
}

impl<'p> Emitter<'p> {
    /// The lowering of a file against contracts that already exist - a program's rather than
    /// a file's. The state is put together in `tools/emit_contracts.nika`;
    /// what stays here is what only Rust reaches (the seeds, the check and the
    /// prover over the parsed file, the view changes).
    #[allow(clippy::too_many_arguments)]
    fn with_contracts(
        parsed: &'p Parsed,
        beside: &[&Parsed],
        build: Build,
        provenance: crate::contracts::Provenance,
        // Both ledgers are the caller's, and counted: a package's files share
        // them, and the emitter's state holds no copy.
        own_contracts: &std::sync::Arc<crate::contracts::Ledger>,
        // **The described crates' boundary** (ADR-rust-boundary-1 D20): whether a call into
        // one can fail, and what it keeps, which the propagation below asks.
        described: &std::sync::Arc<crate::contracts::Ledger>,
        reads: &Reads,
        // The facts of a check already run as `propagation_against` would run
        // it (`emit_std_items_against_at`).
        checked: Option<crate::check::CheckFacts>,
        tables: PackageTables<'p>,
    ) -> Self {
        let seeds_of = tables.seeds.cloned().unwrap_or_else(|| {
            let mut all: Vec<&Parsed> = Vec::from(beside);
            if !all.iter().any(|p| std::ptr::eq(*p, parsed)) {
                all.push(parsed);
            }
            self::seeds_of(&all, described)
        });
        // The check's keep plans, where it made them as this does (#727).
        let mut checked = checked;
        let checked_plans = checked.as_mut().and_then(|facts| facts.keep_plans.take());
        let library = std_ledger();
        let units: Vec<&Parsed> = std::iter::once(parsed)
            .chain(beside.iter().copied())
            .collect();
        let unit_views: Vec<_> = units.iter().map(|p| p.view()).collect();
        let beside_views: Vec<_> = beside.iter().map(|p| p.view()).collect();
        let host = ContractsHost {
            parsed,
            beside,
            units: &units,
            described,
            reads,
            library,
            build: &build,
            seeds: &seeds_of,
            results: tables.results,
            sharing: tables.sharing,
            nonnegative_locals: std::cell::RefCell::new(HashMap::new()),
        };
        let own_methods = match tables.own_methods {
            Some(given) => std::borrow::Cow::Borrowed(given),
            None => std::borrow::Cow::Owned(nikaia_compiler::ty::method_index(own_contracts)),
        };
        let made = nikaia_compiler::emit_contracts::emit_contracts_state(
            &host,
            parsed,
            &unit_views,
            &beside_views,
            &parsed.program,
            std::sync::Arc::clone(own_contracts),
            std::sync::Arc::clone(described),
            library,
            &own_methods,
            std_methods(),
            checked,
            checked_plans,
            &parsed.refused_moves,
            &nikaia_compiler::emit_contracts::EmitContractsBuild {
                leaves_values: build.leaves_values,
                bounds_removed: build.bounds == crate::bounds::BoundsChecks::Removed,
                overflow_removed: build.overflow == crate::bounds::OverflowChecks::Removed,
                trusted: provenance == crate::contracts::Provenance::Trusted,
                crate_root: build.crate_root.to_text(),
                offered_to_rust: build.offered_to_rust,
                a_copy: parsed.copied_from.is_some(),
                every_item_public: build.every_item_public,
                environment_untrusted: crate::contracts::environment_is_untrusted(),
                kani: build.kani,
            },
            tables.graphs.cloned(),
        )
        // `units` starts with the file itself, so it is never empty (#3254).
        .expect("the units start with the file being emitted");
        let nonnegative_bodies = host.nonnegative_locals.take();
        let task_view = build.task_view.is_on();
        Self {
            parsed,
            build,
            s: made.state,
            give_ups: made.give_ups,
            w: std::cell::RefCell::new(Some(EmitWalk {
                task_view,
                ..EmitWalk::fresh()
            })),
            failed: std::cell::RefCell::new(None),
            own_methods,
            seeds: seeds_of,
            nonnegative_bodies,
            main_params: std::cell::RefCell::new(Vec::new()),
            order_proofs: made.order_proofs,
        }
    }

    /// What the emitter looks at and does not own.
    fn world(&self) -> EmitWorld<'_, '_, '_, '_, '_, '_, '_, '_, '_> {
        EmitWorld {
            words: &self.parsed.interner,
            aliases: &self.parsed.aliases,
            items: &self.parsed.program.items,
            library: std_ledger(),
            own_methods: &self.own_methods,
            library_methods: std_methods(),
            weights: &self.parsed.weights,
            spans: &self.parsed.expr_spans,
            origin: &self.parsed.origin,
        }
    }

    /// The same, said of a module rather than of the crate root.
    fn for_entry(mut self, entry: bool) -> Self {
        self.s.entry = entry;
        self
    }

    /// This is `std` itself - see [`emit_std`].
    fn for_std(mut self) -> Self {
        self.s.is_std = true;
        self
    }

    /// A module's items and nothing else - no preamble, no `mod` header.
    fn items_only(&self) -> Result<Lowered> {
        self.unit(false)
    }

    fn program(&self) -> Result<Lowered> {
        self.unit(true)
    }

    /// The unit's text (`tools/emit_program.nika`), with the source map; a
    /// whole program that carries `main` ends with an empty abort table.
    fn unit(&self, whole: bool) -> Result<Lowered> {
        let mut out = Out::empty();
        let crossed = self.nikaia(|walk| {
            self.s
                .emit_program(&self.world(), walk, &mut out, self, whole)
        });
        self.crossed(crossed)?;
        Ok(Lowered {
            rust: out.buf,
            map: SourceMap {
                entries: out.entries,
                checks: out.checks,
            },
            published: self.s.facts.published.clone(),
        })
    }

    // --- Types ---

    /// A type, with the atomic floor for any `Shared` inside it.
    ///
    /// Every position whose count is actually known names it with
    /// [`Emitter::ty_counted`] instead. The floor is what a position nothing
    /// decided gets, which is ADR-037 D9's answer and never a wrong one - only a
    /// slower one.
    fn ty(&self, ty: &Type, lifetimes: Lifetimes) -> String {
        self.nikaia(|walk| {
            self.s.emit_core_ty(
                &self.world(),
                walk,
                self.build.crossings_are_possible(),
                self.build.overlaps_user_code(),
                ty,
                &lifetimes,
            )
        })
    }

    /// **A type the package writes outside a signature** (a grammar rule's
    /// result, the accumulator of a fold): a `pub` type with map parameters
    /// takes what the package fills an ordinary mention with, `Fast` where it
    /// is trusted and `Keyed` where it is not, not the type's default.
    fn ty_filled(&self, ty: &Type, lifetimes: Lifetimes) -> String {
        self.seeded(self.ty(ty, lifetimes))
    }

    /// **A written type, with the hidden map parameters in** (ADR-010 D9),
    /// on the walk this hosted call holds (`tools/emit_seeds.nika`).
    fn seeded(&self, written: String) -> String {
        let mut held = self.w.borrow_mut();
        let walk = held
            .as_mut()
            .expect("a type is filled only inside a hosted call");
        nikaia_compiler::emit_seeds::emit_seeds_seeded(
            &self.s.seeds,
            walk,
            self.s.trusted_input,
            written,
        )
    }
}

/// What `tools/emit_contracts.nika` asks of the parsed file and the analyses
/// only Rust holds; it keeps what the prover proved of the bodies' locals for
/// the emitter that follows.
struct ContractsHost<'a> {
    parsed: &'a Parsed,
    beside: &'a [&'a Parsed],
    units: &'a [&'a Parsed],
    described: &'a crate::contracts::Ledger,
    reads: &'a Reads,
    library: &'a crate::contracts::Ledger,
    build: &'a Build,
    seeds: &'a seeds::Seeds,
    // The package's, where it was made once (`PackageTables::results`).
    results: Option<&'a nikaia_compiler::views::ResultPackage>,
    // The package's (`PackageTables::sharing`).
    sharing: Option<&'a std::collections::BTreeSet<String>>,
    nonnegative_locals: std::cell::RefCell<HashMap<crate::bounds::BodyKey, HashSet<String>>>,
}

impl nikaia_compiler::emit_contracts::EmitContractsHost for ContractsHost<'_> {
    fn propagation_leaving_values(
        &self,
        own: &crate::contracts::Ledger,
        own_methods: &nikaia_compiler::ty::MethodIndex,
    ) -> crate::check::CheckFacts {
        crate::check::propagation_leaving_values(
            self.parsed,
            self.beside,
            own,
            self.described,
            self.reads,
            own_methods,
        )
    }

    fn propagation_against(
        &self,
        own: &crate::contracts::Ledger,
        own_methods: &nikaia_compiler::ty::MethodIndex,
    ) -> crate::check::CheckFacts {
        crate::check::propagation_against_indexed(
            self.parsed,
            self.beside,
            own,
            self.described,
            self.reads,
            own_methods,
        )
    }

    fn proven(
        &self,
        facts: &crate::check::CheckFacts,
        published: &crate::contracts::Ledger,
        own: &crate::contracts::Ledger,
    ) -> nikaia_compiler::emit_contracts::EmitContractsProven {
        // **The ledger's proof of the unit, where it asked the same**
        // (ADR-prover-loops-v1 D16), else proved here.
        let proven = crate::bounds::proven_taken(
            self.parsed,
            self.beside,
            facts,
            &[published, own, std_ledger()],
        );
        *self.nonnegative_locals.borrow_mut() = proven.nonnegative_locals;
        nikaia_compiler::emit_contracts::EmitContractsProven {
            indices: proven.indices.into_iter().collect(),
            arithmetic: proven.arithmetic.into_iter().collect(),
            negations: proven.negations.into_iter().collect(),
            conversions: proven.conversions.into_iter().collect(),
            calls: proven.calls,
            loops: proven.kani_loops,
            derived: proven.derived,
        }
    }

    fn shared(
        &self,
        own: &crate::contracts::Ledger,
        facts: &crate::check::CheckFacts,
    ) -> nikaia_compiler::sharing::Sharing {
        crate::ledger_columns::sharing_analyse_beside(
            self.parsed,
            own,
            self.library,
            self.build.crossings_are_possible(),
            Some(facts),
            self.sharing.unwrap_or(&std::collections::BTreeSet::new()),
        )
    }

    fn has_seeds(&self) -> bool {
        !self.seeds.is_empty()
    }

    fn seeded_calls(&self) -> std::collections::BTreeMap<String, (i64, i64)> {
        self.seeds.calls().clone()
    }

    fn seeds(&self) -> nikaia_compiler::emit_seeds::EmitSeedsTables {
        self.seeds.tables().clone()
    }

    fn carries_input(
        &self,
        own: &crate::contracts::Ledger,
    ) -> std::collections::BTreeMap<i64, std::collections::BTreeSet<String>> {
        crate::views::carried(self.parsed, own, self.library, self.results)
            .into_iter()
            .map(|(at, symbols)| {
                (
                    at as i64,
                    symbols
                        .into_iter()
                        .map(|s| self.parsed.text(s).to_text())
                        .collect(),
                )
            })
            .collect()
    }

    fn buffer_plans(
        &self,
        own: &crate::contracts::Ledger,
        own_methods: &nikaia_compiler::ty::MethodIndex,
        library_methods: &nikaia_compiler::ty::MethodIndex,
    ) -> Vec<nikaia_compiler::buffers::BufferPlan> {
        crate::ledger_columns::keep_buffer_plans_indexed(
            self.parsed,
            Some(&crate::ledger_columns::keep_beside(self.units)),
            own,
            self.library,
            own_methods,
            library_methods,
        )
    }

    fn hole_wraps(&self) -> std::collections::BTreeMap<i64, Vec<(i64, Symbol)>> {
        self.parsed
            .hole_wraps
            .iter()
            .map(|(at, wraps)| (*at as i64, wraps.clone()))
            .collect()
    }
}

// --- Free helpers ---

/// **The same, with the types another file of the package declares**
/// (Part I 9.1, #544): `outside` names the ones known to hold a view, so a
/// struct here that holds an `enum` declared beside this file holds a view
/// too. By name, because a `Symbol` belongs to the parse that interned it.
pub(crate) fn borrowing_structs_beside(
    parsed: &Parsed,
    outside: &std::collections::BTreeSet<String>,
) -> HashSet<Symbol> {
    nikaia_compiler::emit_tables::emit_tables_borrowing_structs_beside(
        &parsed.interner,
        &parsed.program.items,
        outside,
    )
    .into_iter()
    .collect()
}

/// Every view-holding type the files of a package declare, by name: each
/// file's [`borrowing_structs_beside`] read against what the others found,
/// until nothing more is found - a struct in one file can hold an `enum` of a
/// second that holds a struct of a third.
pub(crate) fn package_borrowing(units: &[&Parsed]) -> std::collections::BTreeSet<String> {
    let views: Vec<_> = units.iter().map(|p| p.view()).collect();
    nikaia_compiler::emit_tables::emit_tables_package_borrowing(&views)
}

/// **Every task an `async` form starts**, for `--overlaps`
/// ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md) D32): the
/// report is `tools/order.nika`'s; what it reads is the check's record of each
/// task's wait point and group, and whether a task pauses, both the emitter's
/// (ADR-292b), so it is handed an emitter built as the one that will lower
/// the program.
pub fn task_report(
    parsed: &Parsed,
    source: &str,
    build: Build,
    contracts: &std::sync::Arc<crate::contracts::Ledger>,
) -> String {
    let described = std::sync::Arc::new(crate::contracts::Ledger::blank());
    let emitter = Emitter::with_contracts(
        parsed,
        &[],
        build,
        crate::contracts::Provenance::Trusted,
        contracts,
        &described,
        &Reads::none(),
        None,
        PackageTables::default(),
    );
    let tasks = nikaia_compiler::order::task_report(
        &parsed.program.items,
        &parsed.interner,
        source,
        &emitter.s.facts.async_waits,
        &mut |task: &Expr| emitter.s.task_pauses(&emitter.world(), task),
    );
    // Every `par_iter` call and the execution chosen for it (ADR-async-v7
    // D25, D32): the lambdas the checker handed to a `fan_*` entry.
    let fanned = &emitter.s.facts.pausing_lambdas;
    tasks
        + &nikaia_compiler::order::par_report(
            &parsed.program.items,
            &parsed.interner,
            source,
            &mut |lambda: i64| {
                matches!(
                    fanned.get(&lambda),
                    Some(nikaia_compiler::check_facts::FactPausing::Function(entry))
                        if entry.starts_with("fan_")
                )
            },
            &mut |call: &Expr| emitter.s.task_pauses(&emitter.world(), call),
        )
}

/// **An `f"…"` as the format string the language below reads**
/// ([ADR-309](../../docs/specification/adr/adr-309.md) D9): each run of text
/// as written - an escape and a doubled brace mean there what they mean here
/// - and each hole as `{}`, or `{:spec}` where a format follows its `:`.
pub(crate) fn format_of(parts: &[crate::ast::FPart]) -> String {
    nikaia_compiler::emit_text::format_of(parts)
}

/// Every expression a literal holds - the holes of an interpolated string, and
/// the holes of a template (`tools/emit_holes.nika`). A hole that does not
/// parse yields nothing here. The Rust analyses that still take it as a closure
/// call this until they move.
pub(crate) fn literal_expressions(parsed: &Parsed, expr: &Expr) -> Vec<Expr> {
    nikaia_compiler::emit_holes::emit_holes_literal(parsed, &parsed.interner, expr)
}

/// **The parsed file is what the walks over holes ask**
/// (`tools/emit_holes.nika`): a template's hole parsed once per text at one
/// site, and an `f"…"`'s hole with what the tier pass hands over inside it.
impl nikaia_compiler::emit_holes::EmitHolesHost for Parsed {
    fn hole(&self, site: u32, text: &str) -> nikaia_compiler::emit_holes::EmitHole {
        match Parsed::hole(self, site, text) {
            Ok(expr) => nikaia_compiler::emit_holes::EmitHole::Parsed(expr),
            Err(error) => nikaia_compiler::emit_holes::EmitHole::Refused(error.to_text()),
        }
    }

    fn wrapped_hole(&self, at: u32, hole: &Expr) -> Option<Expr> {
        let wraps = self.hole_wraps.get(&at)?;
        Some(nikaia_compiler::text_tiers_write::tier_hole_wrapped(
            hole, wraps,
        ))
    }

    fn cached_holes(&self) -> std::collections::BTreeMap<(i64, String), Expr> {
        crate::Parsed::cached_holes(self)
            .into_iter()
            .map(|((site, text), expr)| ((site as i64, text), expr))
            .collect()
    }

    fn cached_kept_calls(
        &self,
    ) -> std::collections::BTreeMap<(String, i64), nikaia_compiler::emit_state::EmitKeptCall> {
        crate::Parsed::cached_kept_calls(self)
            .into_iter()
            .map(|(key, (names, call))| {
                (
                    key,
                    nikaia_compiler::emit_state::EmitKeptCall { names, call },
                )
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// The tether: where a buffer lives, written out
// ([ADR-tether-v1](../../docs/specification/adr/adr-tether-v1.md))
// ---------------------------------------------------------------------------

impl Emitter<'_> {}
