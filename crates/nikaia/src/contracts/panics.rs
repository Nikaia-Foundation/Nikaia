//! Whether a function can panic (ADR-async-v7 D35, #1355).
//!
//! **The walk, the graph and the fixpoint are Nikaia** (`tools/panics.nika`).
//! What stays here is handing in each unit with what its check and the bounds
//! walk (ADR-prover-walk-v1) found, which only Rust holds, and writing the answer into
//! the ledger.
//!
//! The bounds walk is asked only where it can change an answer: a first round
//! leaves every check out, and a unit is proved only where one of its
//! functions then answers "cannot panic" and has a check. A unit not proved
//! counts each of its checks as a site.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::{BTreeMap, BTreeSet};

use super::Ledger;
use crate::ast::Expr;
use crate::check::{Checked, MethodCalls};
use crate::parser::Parsed;
use nikaia_compiler::panics::{self as nika, PanicFacts, PanicsGraph};
use nikaia_compiler::throws::MethodsCalled;

/// **What a task's walk is handed** (D35): the unit's checks, each a site,
/// nothing proved; the checker asks the same (`check_core_async_crash`).
pub fn task_facts(facts: Option<&crate::check::CheckFacts>) -> PanicFacts {
    let empty = crate::check::CheckFacts::empty();
    let facts = facts.unwrap_or(&empty);
    PanicFacts {
        checked: true,
        arithmetic: facts.arithmetic.clone(),
        negations: facts.negations.clone(),
        shifts: facts.shifts.clone(),
        map_keys: facts.map_keys.keys().map(|(key, _)| *key).collect(),
        proven_indices: BTreeSet::new(),
        proven_arithmetic: BTreeSet::new(),
        proven_negations: BTreeSet::new(),
        placed: facts.placed_in_block.clone(),
    }
}

/// Give every function of this package its `panics`; a unit `proved_as`
/// names is lowered as that parse, which takes the unit's proof
/// (ADR-prover-loops-v1 D18); a unit `walked_as` names is proved as that
/// parse, which hands it its proof (`nikaia test`, D18).
pub fn infer(
    ledger: &mut Ledger,
    units: &[&Parsed],
    proved_as: &[Option<&Parsed>],
    walked_as: &[Option<&Parsed>],
    library: &Ledger,
    resolved: &BTreeMap<String, MethodCalls>,
    checked: &[Checked],
) {
    let mut graph = PanicsGraph {
        methods: resolved
            .iter()
            .map(|(key, calls)| {
                let called = MethodsCalled {
                    resolved: calls.resolved.clone(),
                    unseen: calls.unresolved,
                    fields: calls.fields_called.clone(),
                    swallowed: Default::default(),
                };
                (key.clone(), called)
            })
            .collect(),
        reaches: BTreeMap::new(),
    };
    let facts_of = |at: usize, proven: Option<crate::bounds::Proven>| -> PanicFacts {
        let empty = crate::check::CheckFacts::empty();
        let facts = checked.get(at).map(|c| &c.facts).unwrap_or(&empty);
        let checked = proven.is_some();
        let proven = proven.unwrap_or_else(crate::bounds::Proven::none);
        PanicFacts {
            checked,
            arithmetic: facts.arithmetic.clone(),
            negations: facts.negations.clone(),
            shifts: facts.shifts.clone(),
            map_keys: facts.map_keys.keys().map(|(key, _)| *key).collect(),
            proven_indices: proven.indices,
            proven_arithmetic: proven.arithmetic,
            proven_negations: proven.negations,
            placed: facts.placed_in_block.clone(),
        }
    };
    let walk = |graph: &mut PanicsGraph, at: usize, facts: &PanicFacts, own: &Ledger| {
        let parsed = units[at];
        nika::unit_panics(
            &parsed.program,
            &parsed.interner,
            &mut |expr: &Expr| crate::emit::literal_expressions(parsed, expr),
            facts,
            own,
            library,
            graph,
        )
    };
    // The first round: every check left out.
    let mut walked = Vec::new();
    for at in 0..units.len() {
        walked.push(walk(&mut graph, at, &facts_of(at, None), ledger));
    }
    let first = nika::panics_callees_first(&graph, ledger);
    // The second: each check a site, but where the walk proved it. The units
    // worth proving are proved on every core (#1277), in a project's build as
    // in `lower-std`'s (#1949): `proofs::in_parallel` carries the build's
    // thread-local state to the workers.
    let worth: Vec<usize> = nika::panics_worth(&graph, &first, &walked)
        .into_iter()
        .map(|at| at as usize)
        .collect();
    // **The parses the walks prove** (ADR-prover-loops-v1 D18): a unit's
    // own, or the one `walked_as` names, which hands its proof to the unit.
    let walking: Vec<&Parsed> = (0..units.len())
        .map(|at| walked_as.get(at).copied().flatten().unwrap_or(units[at]))
        .collect();
    let own: &Ledger = ledger;
    // **The package's ledger hashed once for every unit's question** (#4224):
    // each unit's question hashes only what it published before it.
    let own_hashed = std::sync::OnceLock::new();
    let own_hashed = || Some(own_hashed.get_or_init(|| crate::BoundsHashed::of(own)));
    // Read here: the workers below do not see this thread's build.
    let book_written = crate::project::proofs_written();
    let beside_of = |at: usize| -> Vec<&Parsed> {
        walking
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| *other)
            .collect()
    };
    // **Each unit's facts with its summaries, worked out once** (ADR-359
    // D14): for the walks over its fields and returns and for its proof.
    let summed_facts: Vec<std::sync::OnceLock<crate::check::CheckFacts>> = (0..walking.len())
        .map(|_| std::sync::OnceLock::new())
        .collect();
    let summed_of = |at: usize| -> &crate::check::CheckFacts {
        summed_facts[at].get_or_init(|| {
            let empty = crate::check::CheckFacts::empty();
            let facts = checked.get(at).map(|c| &c.facts).unwrap_or(&empty);
            with_summaries(walking[at], facts, own, library)
        })
    };
    // **Only what the unit published, read before the package's ledger**
    // (#4174): the walk reads the list first-wins, so this is the ledger
    // with the published contracts without a copy of it per unit.
    let published_of = |at: usize| -> Ledger {
        let empty = crate::check::CheckFacts::empty();
        let facts = checked.get(at).map(|c| &c.facts).unwrap_or(&empty);
        nikaia_compiler::prove_run::published_only(own, &facts.published)
    };
    let prove = |at: usize| {
        let beside = beside_of(at);
        // **Through loops, with the unit's published contracts, as its
        // lowering asks** (ADR-prover-loops-v1 D16): the lowering takes this proof
        // rather than proving the unit a second time.
        let published = published_of(at);
        let proven = crate::proofs::in_unit(at, || {
            let summed = summed_of(at);
            crate::bounds_for_lowering(
                walking[at],
                &beside,
                summed,
                &[&published, own, library],
                own_hashed(),
                book_written,
            )
        });
        // **A file lowered with its tests takes this proof** (ADR-prover-loops-v1
        // D18, #3756): proved once with its `test` blocks left in, the parse
        // with the tests as functions is the same source read again.
        if let Some(tested) = proved_as.get(at).copied().flatten() {
            crate::bounds_hand_over(walking[at], tested);
        }
        if !std::ptr::eq(walking[at], units[at]) {
            crate::bounds_hand_over(walking[at], units[at]);
        }
        proven
    };
    // **The package's proof, planned in Nikaia** (ADR-prover-found-facts-v1
    // D4, D11, ADR-prover-graph-v1 D9, #4040; `package_plan.nika`): which
    // files are walked for their found returns, which are proved and in
    // which order, and what each takes of the others. What stays here
    // are the platform calls that hold the build's state and the book
    // (ADR-platform-layer-v1).
    use nikaia_compiler::package_plan as plan_of;
    let besides: Vec<&nikaia_compiler::bounds_frame::BoundsBeside> =
        walking.iter().map(|p| p.bounds_beside()).collect();
    let offered: Vec<Vec<nikaia_compiler::bounds_derived::DerivedFunction>> = (0..walking.len())
        .map(|at| {
            let others: Vec<&nikaia_compiler::bounds_frame::BoundsBeside> = besides
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != at)
                .map(|(_, b)| *b)
                .collect();
            nikaia_compiler::bounds_derived::bounds_offered(
                &walking[at].program,
                &others,
                &walking[at].interner,
            )
        })
        .collect();
    let free: Vec<Vec<String>> = walking
        .iter()
        .map(|p| plan_of::bounds_free_functions(&p.program, &p.interner))
        .collect();
    let worth: Vec<i64> = worth.iter().map(|at| *at as i64).collect();
    let sizes: Vec<i64> = walking
        .iter()
        .map(|p| p.program.items.len() as i64)
        .collect();
    let plan = plan_of::bounds_package_plan(&offered, &besides, &free, &worth, &sizes);
    let mut founds: Vec<Option<nikaia_compiler::bounds_proven::BoundsFound>> =
        vec![None; walking.len()];
    for at in 0..walking.len() {
        let handed = plan_of::bounds_package_handed(&offered, &founds, at as i64);
        crate::bounds_set_across(
            walking[at],
            &crate::Across {
                foreign: handed.foreign,
                ..crate::Across::none()
            },
        );
    }
    // **What each file's functions return, found before any file is
    // proved** (ADR-prover-found-facts-v1 D4, #3840): a call in another
    // file reads it as a call in the same file does, and each file's
    // proof takes its own rather than walking it again; the questions stay
    // in the walked file's book.
    if !plan.finding.is_empty() {
        let order: Vec<usize> = plan.finding.iter().map(|at| *at as usize).collect();
        let found = |at: usize| {
            let published = published_of(at);
            crate::proofs::in_unit(at, || {
                crate::bounds_found_or_kept(
                    walking[at],
                    &beside_of(at),
                    summed_of(at),
                    &[&published, own, library],
                    own_hashed(),
                    book_written,
                )
            })
        };
        for (at, one) in crate::proofs::in_parallel(&order, None, |at| (at, found(at))) {
            founds[at] = Some(one);
        }
        // **One worklist over the files' found returns** (ADR-prover-graph-v1
        // D3, #4043; `package_plan.nika`): a file whose reads of the other
        // files' returns narrowed is walked again with them, on every core,
        // and what it finds is met with what it found; up to its limit of
        // narrowings.
        let mut walked_with = vec![String::new(); walking.len()];
        let mut narrowed = vec![0i64; walking.len()];
        loop {
            let woken = plan_of::bounds_package_wake(
                &offered,
                &besides,
                &founds,
                &plan.finding,
                &mut walked_with,
                &mut narrowed,
            );
            if woken.is_empty() {
                break;
            }
            let order: Vec<usize> = woken.iter().map(|at| *at as usize).collect();
            for &at in &order {
                let handed = plan_of::bounds_package_handed(&offered, &founds, at as i64);
                crate::bounds_set_across(
                    walking[at],
                    &crate::Across {
                        foreign: handed.foreign,
                        returns: plan_of::bounds_package_reads(
                            &offered, &besides, &founds, at as i64,
                        ),
                        ..crate::Across::none()
                    },
                );
            }
            for (at, one) in crate::proofs::in_parallel(&order, None, |at| (at, found(at))) {
                founds[at] = Some(match founds[at].take() {
                    Some(old) => plan_of::bounds_found_meet(&old, &one),
                    None => one,
                });
            }
        }
        for (at, unit) in walking.iter().enumerate() {
            let handed = plan_of::bounds_package_handed(&offered, &founds, at as i64);
            crate::bounds_set_across(
                unit,
                &crate::Across {
                    foreign: handed.foreign,
                    taken: BTreeMap::new(),
                    own: founds[at].clone(),
                    returns: handed.returns,
                },
            );
        }
    }
    // **One worklist over the derived preconditions** (ADR-prover-graph-v1
    // D4, #4043; `package_plan.nika`): every file is proved at once with
    // each claim of its candidates its callers' files may prove; a file
    // whose standing claims a caller's report removed is proved again, on
    // every core, until none is removed.
    let proving: Vec<bool> = plan.proving.clone();
    let mut reports: Vec<Option<BTreeMap<String, Vec<String>>>> = vec![None; walking.len()];
    let mut taken: Vec<Option<BTreeMap<String, Vec<String>>>> = vec![None; walking.len()];
    let mut narrowed = vec![0i64; walking.len()];
    let mut proofs: BTreeMap<usize, crate::bounds::Proven> = BTreeMap::new();
    loop {
        let woken = plan_of::bounds_package_settle(
            &offered,
            &besides,
            &proving,
            &plan.proved,
            &reports,
            &mut taken,
            &mut narrowed,
        );
        if woken.is_empty() {
            break;
        }
        let order: Vec<usize> = woken.iter().map(|at| *at as usize).collect();
        for &at in &order {
            crate::bounds_add_taken(walking[at], taken[at].as_ref().unwrap_or(&BTreeMap::new()));
        }
        for (at, proven) in crate::proofs::in_parallel(&order, None, |at| (at, prove(at))) {
            reports[at] = Some(proven.across.clone());
            proofs.insert(at, proven);
        }
    }
    for at in 0..units.len() {
        let proven = proofs
            .remove(&at)
            .unwrap_or_else(crate::bounds::Proven::none);
        walk(&mut graph, at, &facts_of(at, Some(proven)), ledger);
    }
    // **Whether it builds a list in its task's block** (ADR-327 D13) and
    // its `panics`, callees first (ADR-100 D7).
    nika::panics_settle(&graph, ledger);
}

/// **The unit proved as the build proves it, from the ledger's check**
/// (ADR-269 D5, D18, #3272): what it publishes, before any unit of the
/// package is proved for the build.
pub(super) fn proved_for_the_ledger(
    parsed: &Parsed,
    facts: Option<&crate::check::CheckFacts>,
    own: &Ledger,
    library: &Ledger,
) -> crate::prove::Proved {
    let empty = crate::check::CheckFacts::empty();
    let facts = facts.unwrap_or(&empty);
    let claims: BTreeSet<(i64, i64)> = facts.claims.keys().cloned().collect();
    let comptimes = crate::prove::comptimes_of(
        parsed,
        &facts.comptime_values,
        &facts.whole_lets,
        &facts.method_callees,
        &facts.field_owners,
        &facts.outside,
        &facts.zero_divisors,
        &facts.arithmetic,
        &facts.divisions,
        &facts.unfit_numbers,
        &facts.map_indices,
    );
    crate::prove::prove(parsed, own, library, &claims, &comptimes, None)
}

/// **The unit's facts with the result summaries its check proves** (ADR-359
/// D14, #2684): the ledger's check proves nothing (#727), so the private
/// functions' summaries the program's check hands its lowering are proved
/// here, by the same prover, and the lowering's question matches the
/// ledger's.
fn with_summaries(
    parsed: &Parsed,
    facts: &crate::check::CheckFacts,
    own: &Ledger,
    library: &Ledger,
) -> crate::check::CheckFacts {
    let mut summed = facts.clone();
    summed.summaries = proved_for_the_ledger(parsed, Some(facts), own, library).summaries;
    summed
}
