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

/// Give every function of this package its `panics`; a unit `proved_as`
/// names is lowered as that parse, which takes the unit's proof
/// (ADR-prover-loops-v1 D18); a unit `walked_as` names is proved as that
/// parse, which hands it its proof (`nikaia test`, D18).
#[allow(clippy::too_many_arguments)]
pub(super) fn infer(
    ledger: &mut Ledger,
    units: &[&Parsed],
    proved_as: &[Option<&Parsed>],
    walked_as: &[Option<&Parsed>],
    library: &Ledger,
    resolved: &BTreeMap<String, MethodCalls>,
    checked: &[Checked],
    kept: &KeptSummaries,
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
    // **The package's ledger hashed once** for every unit's questions
    // (#4224): it does not change while the package is proved.
    let own_hashed = std::sync::OnceLock::new();
    let hashed = || own_hashed.get_or_init(|| crate::bounds::Hashed::of(own, library, &walking));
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
    let alike = LedgersAlike::default();
    let summed_of = |at: usize| -> &crate::check::CheckFacts {
        summed_facts[at].get_or_init(|| {
            let empty = crate::check::CheckFacts::empty();
            let facts = checked.get(at).map(|c| &c.facts).unwrap_or(&empty);
            // The parse `requires` proved, or another one walked in its place.
            let kept = std::ptr::eq(walking[at], units[at])
                .then(|| kept.of(at, walking[at], own, facts, &alike))
                .flatten();
            with_summaries(walking[at], facts, own, library, kept)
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
            crate::bounds::proven_for_lowering(
                walking[at],
                &beside,
                summed,
                &[&published, own, library],
                hashed(),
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
    // **The package's proof, planned in Nikaia** (ADR-prover-found-facts-v1
    // D4, D11, ADR-prover-graph-v1 D9, #4040; `package_plan.nika`): which
    // files are walked for their found returns, which are proved and in
    // which order, and what each takes of the others. What stays here
    // are the platform calls that hold the build's state and the book
    // (ADR-platform-layer-v1).
    use nikaia_compiler::package_plan as plan_of;
    let besides: Vec<&nikaia_compiler::bounds_frame::BoundsBeside> =
        walking.iter().map(|p| p.bounds_beside()).collect();
    let mentions = nikaia_compiler::bounds_derived::bounds_mentions(&besides);
    let offered: Vec<Vec<nikaia_compiler::bounds_derived::DerivedFunction>> = (0..walking.len())
        .map(|at| {
            nikaia_compiler::bounds_derived::bounds_offered(
                &walking[at].program,
                besides[at],
                &mentions,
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
    let tall: Vec<bool> = walking
        .iter()
        .map(|p| plan_of::bounds_publishes_height(&p.program, &p.interner))
        .collect();
    let plan = plan_of::bounds_package_plan(&offered, &besides, &free, &worth, &sizes, &tall);
    let mut founds: Vec<Option<crate::bounds::Found>> = vec![None; walking.len()];
    for at in 0..walking.len() {
        let handed = plan_of::bounds_package_handed(&offered, &founds, at as i64);
        crate::bounds::set_across(
            walking[at],
            crate::bounds::Across {
                foreign: handed.foreign,
                ..Default::default()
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
                crate::bounds::found(
                    walking[at],
                    &beside_of(at),
                    summed_of(at),
                    &[&published, own, library],
                    hashed(),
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
                crate::bounds::set_across(
                    walking[at],
                    crate::bounds::Across {
                        foreign: handed.foreign,
                        returns: plan_of::bounds_package_reads(
                            &offered, &besides, &founds, at as i64,
                        ),
                        ..Default::default()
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
            crate::bounds::set_across(
                unit,
                crate::bounds::Across {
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
            crate::bounds::add_taken(walking[at], taken[at].clone().unwrap_or_default());
        }
        for (at, proven) in crate::proofs::in_parallel(&order, None, |at| (at, prove(at))) {
            reports[at] = Some(proven.across.clone());
            proofs.insert(at, proven);
        }
    }
    for at in 0..units.len() {
        let proven = proofs.remove(&at).unwrap_or_default();
        walk(&mut graph, at, &facts_of(at, Some(proven)), ledger);
    }
    // **The heights found of what `pub` functions hand back**
    // (ADR-recursion-depth-v1 D3, #4793).
    plan_of::bounds_package_heights(ledger, &founds);
    // **Whether it builds a list in its task's block** (ADR-327 D13) and
    // its `panics`, callees first (ADR-100 D7).
    nika::panics_settle(&graph, ledger);
}

/// **What the ledger's proof of each unit found for its result summaries**
/// (ADR-359 D14), kept from the last round of `requires`: `panics` asks the
/// same proof of the same parse again, and takes it from here where nothing
/// the proof reads has changed since.
#[derive(Default)]
pub(super) struct KeptSummaries {
    of: BTreeMap<usize, KeptProof>,
}

struct KeptProof {
    /// The package's ledger as this proof read it, shared by its round.
    ledger: std::sync::Arc<Ledger>,
    claims: BTreeSet<(i64, i64)>,
    comptimes: crate::prove::Comptimes,
    asked: BTreeSet<String>,
    summaries: Summaries,
}

type Summaries = BTreeMap<String, nikaia_compiler::bounds_walk::Ensured>;

/// Each kept round's ledger against the one `panics` reads, compared once:
/// the functions whose precondition alone changed, or `None` where more did.
#[derive(Default)]
struct LedgersAlike {
    of: std::sync::Mutex<BTreeMap<usize, Option<std::sync::Arc<BTreeSet<String>>>>>,
}

impl LedgersAlike {
    fn changed(
        &self,
        before: &std::sync::Arc<Ledger>,
        now: &Ledger,
    ) -> Option<std::sync::Arc<BTreeSet<String>>> {
        let round = std::sync::Arc::as_ptr(before) as usize;
        let mut of = self
            .of
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        of.entry(round)
            .or_insert_with(|| only_requires_changed(before, now).map(std::sync::Arc::new))
            .clone()
    }
}

/// The functions whose `requires` (and the `assert`s it came `from`) differ
/// between the two, or `None` where anything else a proof reads does. `lands`
/// is the bounds walk's, which the ledger's proof does not ask.
fn only_requires_changed(before: &Ledger, now: &Ledger) -> Option<BTreeSet<String>> {
    if before.types != now.types || before.functions.len() != now.functions.len() {
        return None;
    }
    let mut changed = BTreeSet::new();
    for ((key, old), (name, new)) in before.functions.iter().zip(now.functions.iter()) {
        if key != name {
            return None;
        }
        if old == new {
            continue;
        }
        let mut same = old.clone();
        same.lands.clone_from(&new.lands);
        same.requires.clone_from(&new.requires);
        same.from.clone_from(&new.from);
        if same != *new {
            return None;
        }
        if old.requires != new.requires || old.from != new.from {
            changed.insert(key.clone());
        }
    }
    Some(changed)
}

impl KeptSummaries {
    /// Unit `at` proved for its preconditions against `ledger`.
    pub(super) fn keep(
        &mut self,
        at: usize,
        facts: Option<&crate::check::CheckFacts>,
        ledger: &std::sync::Arc<Ledger>,
        asked: BTreeSet<String>,
        summaries: Summaries,
        parsed: &Parsed,
    ) {
        let empty = crate::check::CheckFacts::empty();
        let (claims, comptimes) = asked_with(parsed, facts.unwrap_or(&empty));
        let proof = KeptProof {
            ledger: ledger.clone(),
            claims,
            comptimes,
            asked,
            summaries,
        };
        self.of.insert(at, proof);
    }

    /// The summaries of unit `at`, where its proof against `own` with
    /// `facts` would read what the kept one read.
    fn of(
        &self,
        at: usize,
        parsed: &Parsed,
        own: &Ledger,
        facts: &crate::check::CheckFacts,
        alike: &LedgersAlike,
    ) -> Option<&Summaries> {
        let kept = self.of.get(&at)?;
        let changed = alike.changed(&kept.ledger, own)?;
        if !changed.is_disjoint(&kept.asked) {
            return None;
        }
        let (claims, mut comptimes) = asked_with(parsed, facts);
        let before = &kept.comptimes.outside.results;
        if alike_where_named(parsed, before, &comptimes) {
            comptimes.outside.results.clone_from(before);
        }
        (claims == kept.claims && comptimes == kept.comptimes).then_some(&kept.summaries)
    }
}

/// Whether the functions whose result comes from outside are the same before
/// and now, as far as the unit can ask for one: the prover looks one up by the
/// method the check resolved a call to, or by the name of a call, whose every
/// part is a word of the unit. The set itself is the whole package's.
fn alike_where_named(
    parsed: &Parsed,
    before: &BTreeMap<String, String>,
    now: &crate::prove::Comptimes,
) -> bool {
    let results = &now.outside.results;
    let mut other = before
        .iter()
        .filter(|(key, source)| results.get(*key) != Some(*source))
        .chain(results.iter().filter(|(key, _)| !before.contains_key(*key)))
        .map(|(key, _)| key.as_str())
        .peekable();
    if other.peek().is_none() {
        return true;
    }
    let methods: BTreeSet<&str> = now.method_callees.values().map(|m| m.as_str()).collect();
    let words = &parsed.interner;
    let known: BTreeSet<&str> = (0..words.len())
        .flat_map(|at| {
            words
                .resolve(winnow_grammar::Symbol::from_index(at as u32))
                .split("::")
        })
        .collect();
    !other.any(|key| methods.contains(key) || key.split("::").all(|part| known.contains(part)))
}

/// What the ledger's proof of a unit is asked with, from its check.
fn asked_with(
    parsed: &Parsed,
    facts: &crate::check::CheckFacts,
) -> (BTreeSet<(i64, i64)>, crate::prove::Comptimes) {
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
    (facts.claims.keys().cloned().collect(), comptimes)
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
    let (claims, comptimes) = asked_with(parsed, facts.unwrap_or(&empty));
    crate::prove::prove(
        parsed,
        own,
        library,
        &claims,
        &comptimes,
        None,
        &BTreeMap::new,
    )
}

/// **The unit's facts with the result summaries its check proves** (ADR-359
/// D14, #2684): the ledger's check proves nothing (#727), so the private
/// functions' summaries the program's check hands its lowering are proved
/// here, by the same prover, and the lowering's question matches the
/// ledger's. `kept` is that proof's answer, where `requires` had it already.
fn with_summaries(
    parsed: &Parsed,
    facts: &crate::check::CheckFacts,
    own: &Ledger,
    library: &Ledger,
    kept: Option<&Summaries>,
) -> crate::check::CheckFacts {
    let mut summed = facts.clone();
    summed.summaries = match kept {
        Some(kept) => kept.clone(),
        None => proved_for_the_ledger(parsed, Some(facts), own, library).summaries,
    };
    summed
}
