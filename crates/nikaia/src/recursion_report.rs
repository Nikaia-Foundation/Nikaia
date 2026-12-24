//! `--terminates` and `--stack` (ADR-termination-v1, #1577), over
//! `recursion_run.nika`. What stays here is the walks' one call on every
//! core, which carries the thread's book and settings along.

use crate::check::Checked;
use crate::contracts::Ledger;
use crate::parser::Parsed;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

/// **The two reports over one package**: of `units`, their `sources` and
/// `paths`, each checked against `own`.
pub fn reports(
    units: &[&Parsed],
    sources: &[&str],
    paths: &[String],
    checked: &[Checked],
    own: &Ledger,
    library: &Ledger,
    [terminates, stack]: [bool; 2],
) -> crate::RecursionReports {
    let graph = crate::recursion_over(units, sources, paths, checked, own, library);
    let order: Vec<usize> = crate::recursion_order(units)
        .into_iter()
        .map(|at| at as usize)
        .collect();
    let measured = crate::proofs::in_parallel(&order, None, |at| {
        let facts = &checked[at].facts;
        crate::recursion_measured(units, at as i64, facts, &graph, own, library, terminates)
    });
    crate::recursion_told(&graph, &measured, own, terminates, stack)
}
