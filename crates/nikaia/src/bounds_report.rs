#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/bounds_report.rs
//
// `--bounds`: every index into a list and every `+`, `-` and `*` the
// optimizations of ADR-prover-checks-v2 may drop the check of, and what became of each
// (#389).
//
// An author could see what `proven-bounds-checks` and `proven-overflow-checks`
// proved only by reading the lowered Rust for `proven::read` and
// `<T>::wrapping_*`. `--asserts` already answers the same question for written
// claims (ADR-269 D7); this is that report for the checks the compiler writes
// itself. It explains a decision and changes none, as `--trust` and `--tethers`
// do.
//
// **The reason a check stayed is the shape that stopped the walk, read off the
// site**, not a trace of the solver: a field, a list of lists, a product of two
// unknowns, a call's result, or none of those - a value the walk has no bound
// for, which is a counter, a loop or a length. Those are `solver-workload.md`
// §8.4's categories, each with the issue that would supply the fact. It names
// where the next fact pays off; it does not prove that the fact would be
// enough.

use crate::bounds::{BoundsChecks, OverflowChecks};
use crate::parser::Parsed;
use nikaia_compiler::bounds_report::{
    BoundsReportFacts, bounds_report_checked, bounds_report_trace, bounds_report_trace_rows,
};
use nikaia_compiler::ty::Ledger;

/// **The line `--bounds-trace` asks about** (#1495), `LINE` or `FILE:LINE`,
/// set once from the command line: a development aid, read where a report is
/// written, so no caller between passes it on.
static TRACE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Sets the line `--bounds-trace` asks about, for every report of the run.
pub fn trace_at(asked: String) {
    let _ = TRACE.set(asked);
}

/// The report, for one file. What is proved does not depend on what the
/// build drops (ADR-prover-checks-v2 D9), only on `through_loops`
/// (`prove-through-loops:on`, ADR-prover-loops-v1 D10); the first line says whether this
/// build writes it without its check. `unproved_warn`
/// (`unproved-claims = "warn"`) says an index data from outside reaches and
/// nothing proves is checked, not refused (ADR-prover-refusals-v1 D8, D10).
#[allow(clippy::too_many_arguments)]
pub fn report(
    parsed: &Parsed,
    beside: &[&Parsed],
    source: &str,
    path: &str,
    own: &Ledger,
    library: &Ledger,
    bounds: BoundsChecks,
    overflow: OverflowChecks,
    through_loops: bool,
    unproved_warn: bool,
) -> String {
    report_built(
        parsed,
        beside,
        &[],
        &crate::assets::Reads::none(),
        source,
        path,
        own,
        library,
        bounds,
        overflow,
        through_loops,
        unproved_warn,
    )
}

/// [`report`], **checked as the build checks it** (#2161): with the
/// program's files and what the build may read and compile, so that a
/// `comptime` a call computes is the value it is in the build (ADR-359 D7),
/// as `--asserts` checks it.
#[allow(clippy::too_many_arguments)]
pub fn report_built(
    parsed: &Parsed,
    beside: &[&Parsed],
    program: &[&Parsed],
    reads: &crate::assets::Reads,
    source: &str,
    path: &str,
    own: &Ledger,
    library: &Ledger,
    bounds: BoundsChecks,
    overflow: OverflowChecks,
    through_loops: bool,
    unproved_warn: bool,
) -> String {
    report_keeping(
        parsed,
        beside,
        program,
        reads,
        &crate::check::Newly::new(),
        source,
        path,
        own,
        library,
        bounds,
        overflow,
        through_loops,
        unproved_warn,
    )
    .0
}

/// [`report_built`] with the contracts that moved the build's check reads,
/// **and the check it ran**, which the build then takes for that unit
/// rather than asking it again (#727).
#[allow(clippy::too_many_arguments)]
pub fn report_keeping(
    parsed: &Parsed,
    beside: &[&Parsed],
    program: &[&Parsed],
    reads: &crate::assets::Reads,
    newly: &crate::check::Newly,
    source: &str,
    path: &str,
    own: &Ledger,
    library: &Ledger,
    bounds: BoundsChecks,
    overflow: OverflowChecks,
    through_loops: bool,
    unproved_warn: bool,
) -> (String, crate::check::Checked) {
    let checked = crate::check::check_against(
        parsed,
        program,
        own,
        library,
        &std::collections::BTreeSet::new(),
        newly,
        reads,
    );
    let said = report_checked(
        parsed,
        beside,
        source,
        path,
        &checked,
        own,
        library,
        bounds,
        overflow,
        through_loops,
        unproved_warn,
    );
    (said, checked)
}

/// The same over a check the caller ran: `lower-std --bounds` checks each file
/// of the tools package with the others beside it (#1053), as `lower-std`
/// does, where [`report`] checks the file alone.
#[allow(clippy::too_many_arguments)]
pub fn report_checked(
    parsed: &Parsed,
    beside: &[&Parsed],
    source: &str,
    path: &str,
    checked: &crate::check::Checked,
    own: &Ledger,
    library: &Ledger,
    bounds: BoundsChecks,
    overflow: OverflowChecks,
    through_loops: bool,
    unproved_warn: bool,
) -> String {
    let published = crate::prove::with_published(own, &checked.facts.published);
    let asked = TRACE.get();
    let trace = asked
        .map(|asked| bounds_report_trace(source, path, asked))
        .unwrap_or_default();
    // **The ledger's proof where it answered the same question** (#2711):
    // through loops, the same facts and contracts; else a walk. **A trace
    // only prints** (#4340, ADR-prover-graph-v1 D4): the verdicts come from
    // that proof whatever line `--bounds-trace` asks about, and a trace walks
    // again apart from it, only to show the goals and facts.
    let ledgers = [&published, library];
    let proven = match through_loops {
        true => {
            crate::bounds::proven_kept_or_walked(parsed, beside, &checked.facts, &ledgers, None)
        }
        false => crate::bounds::proven(
            parsed,
            beside,
            &checked.facts,
            &ledgers,
            &std::collections::BTreeSet::new(),
            false,
        ),
    };
    let shown = match trace.is_empty() {
        true => Vec::new(),
        false => {
            crate::bounds::proven_traced(
                parsed,
                beside,
                &checked.facts,
                &ledgers,
                &std::collections::BTreeSet::new(),
                through_loops,
                &trace,
            )
            .trace
        }
    };
    // **The sites a proof would rest on another package's writes** (#4009):
    // walked again only where an index stayed checked.
    let open = checked
        .facts
        .list_indices
        .iter()
        .any(|at| !proven.indices.contains(at));
    let opened = match open {
        true => crate::bounds::proven_opened(parsed, beside, &checked.facts, &ledgers, None)
            .into_iter()
            .filter(|(at, _)| !proven.indices.contains(at))
            .collect(),
        false => std::collections::BTreeMap::new(),
    };
    let traced = match asked {
        Some(asked) if !trace.is_empty() => bounds_report_trace_rows(source, asked, &shown),
        _ => String::new(),
    };
    // The package's graph of places around the line asked (ADR-prover-graph-v1
    // D2, #4042; `package_graph.nika`): built only for a trace of one line.
    let traced = match trace.len() == 2 {
        true => {
            let mut programs = vec![&parsed.program];
            let mut words = vec![&parsed.interner];
            for other in beside {
                programs.push(&other.program);
                words.push(&other.interner);
            }
            let graph = nikaia_compiler::package_graph::bounds_graph(&programs, &words, library);
            traced
                + &nikaia_compiler::package_graph::bounds_graph_trace(&graph, 0, trace[0], trace[1])
        }
        false => traced,
    };
    let (programs, words, callers) =
        crate::bounds::callers_of(parsed, beside, source, path, &proven);
    let facts = BoundsReportFacts {
        lists: checked.facts.list_indices.clone(),
        arithmetic: checked.facts.arithmetic.clone(),
        divisions: checked.facts.divisions.clone(),
        negations: checked.facts.negations.clone(),
        proven_indices: proven.indices.iter().copied().collect(),
        proven_arithmetic: proven.arithmetic.iter().copied().collect(),
        proven_below: proven.below.iter().map(|(at, l)| (*at, *l)).collect(),
        proven_negations: proven.negations.iter().copied().collect(),
        open_appends: proven.appends_open.iter().copied().collect(),
        derived: proven.derived,
        gates: proven.gates,
        outside: checked.facts.outside_indices.clone(),
        unproved_warn,
        opened,
        callers,
    };
    let report = bounds_report_checked(
        &programs,
        &words,
        source,
        path,
        &facts,
        &bounds,
        &overflow,
        &mut |e: &crate::ast::Expr| crate::emit::literal_expressions(parsed, e),
    );
    report + &traced
}

/// **The derived preconditions as the reports write them** (ADR-prover-found-facts-v1 D14), for
/// `--asserts`: the walk `--bounds` runs, over a check the caller ran, gives
/// them; `bounds_report_derived` writes each with the lines of its calls.
/// Beside them, each type's rules the walk looked for, found or not, with
/// why (`rules_report`, ADR-369 D5).
pub fn derived(
    parsed: &Parsed,
    beside: &[&Parsed],
    source: &str,
    checked: &crate::check::Checked,
    own: &Ledger,
    library: &Ledger,
    through_loops: bool,
) -> (Vec<String>, Vec<String>) {
    let published = crate::prove::with_published(own, &checked.facts.published);
    let proven = crate::bounds::proven_asked(
        parsed,
        beside,
        &checked.facts,
        &[&published, library],
        &std::collections::BTreeSet::new(),
        through_loops,
        &[],
        true,
    );
    (
        nikaia_compiler::bounds_report::bounds_report_derived(&proven.derived, source),
        proven.rules,
    )
}

/// **`unproved-checks = "error"`'s refusals** (ADR-prover-refusals-v1 D5, `NK1313`): each
/// index, overflow and division of the file the walk does not prove, over
/// the facts of a check the caller ran. The proof is the build's own, through
/// loops as in every build (ADR-prover-loops-v1 D14, #5396): what is refused
/// is what `--bounds` lists as checked, and the lowering takes the same proof.
///
/// **The sites a proof would rest on another package's writes**
/// (ADR-prover-found-facts-v1 D3, `NK1316`, #4009): where an index stayed
/// unproved, a second walk with the `pub` fields of `pub` types opened
/// (`proven_opened`, once per file and shared with `report_checked`, #4221)
/// names them; a warning unless `refuses`, and only those sites are
/// reported then.
#[allow(clippy::too_many_arguments)]
pub fn unproved(
    parsed: &Parsed,
    beside: &[&Parsed],
    source: &str,
    facts: &nikaia_compiler::check_facts::CheckFacts,
    own: &Ledger,
    library: &Ledger,
    alike: Option<&crate::bounds::Alike>,
    refuses: bool,
) -> Vec<nikaia_compiler::check_state::CheckFinding> {
    // The file's published contracts before the package's ledger, as the
    // ledger's own proof hands them (#4174), so what every file reads alike
    // can be read of the tables made once, `alike` (#5048).
    let published = nikaia_compiler::prove_run::published_only(own, &facts.published);
    let ledgers = [&published, own, library];
    let alike = alike.and_then(|a| Some((a, crate::bounds::place_among(parsed, beside)?)));
    let proven = crate::bounds::proven_kept_or_walked(parsed, beside, facts, &ledgers, alike);
    let open = facts
        .list_indices
        .iter()
        .any(|at| !proven.indices.contains(at));
    let opened = match open {
        true => crate::bounds::proven_opened(parsed, beside, facts, &ledgers, alike)
            .into_iter()
            .filter(|(at, _)| !proven.indices.contains(at))
            .collect(),
        false => std::collections::BTreeMap::new(),
    };
    let (programs, words, callers) = crate::bounds::callers_of(parsed, beside, source, "", &proven);
    let facts = BoundsReportFacts {
        lists: facts.list_indices.clone(),
        arithmetic: facts.arithmetic.clone(),
        divisions: facts.divisions.clone(),
        negations: facts.negations.clone(),
        proven_indices: proven.indices.iter().copied().collect(),
        proven_arithmetic: proven.arithmetic.iter().copied().collect(),
        proven_below: proven.below.iter().map(|(at, l)| (*at, *l)).collect(),
        proven_negations: proven.negations.iter().copied().collect(),
        open_appends: proven.appends_open.iter().copied().collect(),
        derived: proven.derived,
        gates: proven.gates,
        outside: facts.outside_indices.clone(),
        unproved_warn: false,
        opened,
        callers,
    };
    nikaia_compiler::bounds_report::bounds_report_unproved(
        &programs,
        &words,
        source,
        &facts,
        &mut |e: &crate::ast::Expr| crate::emit::literal_expressions(parsed, e),
        refuses,
    )
}
