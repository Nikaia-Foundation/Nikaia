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
        let proven = proven.unwrap_or_default();
        PanicFacts {
            checked,
            arithmetic: facts.arithmetic.clone(),
            negations: facts.negations.clone(),
            shifts: facts.shifts.clone(),
            map_keys: facts.map_keys.keys().map(|(key, _)| *key).collect(),
            proven_indices: proven.indices.iter().copied().collect(),
            proven_arithmetic: proven.arithmetic.iter().copied().collect(),
            proven_negations: proven.negations.iter().copied().collect(),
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
    let published_of = |at: usize| -> Ledger {
        let empty = crate::check::CheckFacts::empty();
        let facts = checked.get(at).map(|c| &c.facts).unwrap_or(&empty);
        nikaia_compiler::prove_run::prove_with_published(own, &facts.published)
    };
    let prove = |at: usize| {
        let beside = beside_of(at);
        // **Through loops, with the unit's published contracts, as its
        // lowering asks** (ADR-prover-loops-v1 D16): the lowering takes this proof
        // rather than proving the unit a second time.
        let published = published_of(at);
        let proven = crate::proofs::in_unit(at, || {
            let summed = summed_of(at);
            crate::bounds::proven_for_lowering(
                walking[at],
                &beside,
                summed,
                &[&published, library],
                book_written,
            )
        });
        // **A file lowered with its tests takes this proof** (ADR-prover-loops-v1
        // D18, #3756): proved once with its `test` blocks left in, the parse
        // with the tests as functions is the same source read again.
        if let Some(tested) = proved_as.get(at).copied().flatten() {
            crate::bounds::hand_over(walking[at], tested);
        }
        if !std::ptr::eq(walking[at], units[at]) {
            crate::bounds::hand_over(walking[at], units[at]);
        }
        proven
    };
    // **The package's files in waves** (ADR-prover-found-facts-v1 D11,
    // #1402): a file is proved after every file that calls one of its private
    // functions, each asked there what the function's body could use, and
    // takes what all those calls proved (`tools/bounds_derived.nika`). A
    // file that calls one is proved even where it is not worth it, as its
    // lowering would prove it.
    let besides: Vec<&nikaia_compiler::bounds_frame::BoundsBeside> =
        walking.iter().map(|p| p.bounds_beside()).collect();
    let others = |at: usize| -> Vec<&nikaia_compiler::bounds_frame::BoundsBeside> {
        besides
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, b)| *b)
            .collect()
    };
    let offered: Vec<Vec<nikaia_compiler::bounds_derived::DerivedFunction>> = (0..walking.len())
        .map(|at| {
            nikaia_compiler::bounds_derived::bounds_offered(
                &walking[at].program,
                &others(at),
                &walking[at].interner,
            )
        })
        .collect();
    let foreign = |at: usize| -> Vec<nikaia_compiler::bounds_derived::DerivedFunction> {
        offered
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .flat_map(|(_, f)| f.iter().cloned())
            .collect()
    };
    for (at, unit) in walking.iter().enumerate() {
        crate::bounds::set_across(
            unit,
            crate::bounds::Across {
                foreign: foreign(at),
                ..Default::default()
            },
        );
    }
    let mut proving: BTreeSet<usize> = worth.iter().copied().collect();
    for at in 0..walking.len() {
        if nikaia_compiler::bounds_derived::derived_asks(&offered, besides[at], at as i64) {
            proving.insert(at);
        }
    }
    // **What each file's functions return, found before any file is
    // proved** (ADR-prover-found-facts-v1 D4, #3840): a call in another
    // file reads it as a call in the same file does, and each file's
    // proof takes its own rather than walking it again. Walked are the
    // files proved and those that declare a name another file says; the
    // questions stay in the walked file's book.
    let mut founds: BTreeMap<usize, crate::bounds::Found> = BTreeMap::new();
    if walking.len() > 1 {
        let order: Vec<usize> = (0..walking.len())
            .filter(|at| {
                proving.contains(at)
                    || free_functions(walking[*at]).iter().any(|name| {
                        besides.iter().enumerate().any(|(other, b)| {
                            other != *at && (b.called.contains(name) || b.names.contains(name))
                        })
                    })
            })
            .collect();
        let found = |at: usize| {
            let published = published_of(at);
            crate::proofs::in_unit(at, || {
                crate::bounds::found(
                    walking[at],
                    &beside_of(at),
                    summed_of(at),
                    &[&published, library],
                    book_written,
                )
            })
        };
        for (at, one) in crate::proofs::in_parallel(&order, None, |at| (at, found(at))) {
            founds.insert(at, one);
        }
        // A name two files find has none: a call is resolved by its name.
        let mut said: BTreeMap<&String, usize> = BTreeMap::new();
        for one in founds.values() {
            for name in one.returns.keys() {
                *said.entry(name).or_default() += 1;
            }
        }
        for (at, unit) in walking.iter().enumerate() {
            let returns = founds
                .iter()
                .filter(|(other, _)| **other != at)
                .flat_map(|(_, one)| one.returns.iter())
                .filter(|(name, _)| said.get(name) == Some(&1))
                .map(|(name, one)| (name.clone(), one.clone()))
                .collect();
            crate::bounds::set_across(
                unit,
                crate::bounds::Across {
                    foreign: foreign(at),
                    taken: BTreeMap::new(),
                    own: founds.get(&at).cloned(),
                    returns,
                },
            );
        }
    }
    let mut reports: Vec<Option<BTreeMap<String, Vec<String>>>> = vec![None; walking.len()];
    let mut proofs: BTreeMap<usize, crate::bounds::Proven> = BTreeMap::new();
    for wave in nikaia_compiler::bounds_derived::derived_waves(&offered, &besides) {
        for &at in &wave {
            let at = at as usize;
            let heard: Vec<Option<BTreeMap<String, Vec<String>>>> = reports
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != at)
                .map(|(_, r)| r.clone())
                .collect();
            let taken =
                nikaia_compiler::bounds_derived::derived_taken(&offered[at], &others(at), &heard);
            if !taken.is_empty() {
                crate::bounds::add_taken(walking[at], taken);
            }
        }
        // The largest first, so no core is left with a long file at the end.
        let mut order: Vec<usize> = wave
            .iter()
            .map(|at| *at as usize)
            .filter(|at| proving.contains(at))
            .collect();
        order.sort_by_key(|at| std::cmp::Reverse(walking[*at].program.items.len()));
        for (at, proven) in crate::proofs::in_parallel(&order, None, |at| (at, prove(at))) {
            reports[at] = Some(proven.across.clone());
            proofs.insert(at, proven);
        }
    }
    for at in 0..units.len() {
        let proven = proofs.remove(&at).unwrap_or_default();
        walk(&mut graph, at, &facts_of(at, Some(proven)), ledger);
    }
    // **Whether it builds a list in its task's block** (ADR-327 D13) and
    // its `panics`, callees first (ADR-100 D7).
    nika::panics_settle(&graph, ledger);
}

/// The names of `parsed`'s free functions: those another file may call by
/// name alone, whose found returns it reads (#3840).
fn free_functions(parsed: &Parsed) -> Vec<String> {
    parsed
        .program
        .items
        .iter()
        .filter_map(|item| match &item.node {
            crate::ast::Item::Fn {
                name: Some(name),
                receiver: None,
                ..
            } => Some(parsed.text(*name).to_text()),
            _ => None,
        })
        .collect()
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
