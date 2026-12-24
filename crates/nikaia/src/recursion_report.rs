//! `--terminates` and `--stack` (ADR-termination-v1, #1577).
//!
//! **The graph, the classes and the rows are Nikaia** (`recursion.nika`), the
//! measures too (`measures_walk.nika`). What stays here is handing in each
//! file's check and the bounds walk's answers, which only Rust holds.

use crate::check::Checked;
use crate::contracts::Ledger;
use crate::parser::Parsed;
use nikaia_compiler::recursion;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

/// **The graph of a package's calls** (`recursion.nika`): `methods` and
/// `stored` are what the checks of its units found, joined; `sources` and
/// `paths` say only where a call stands.
#[allow(clippy::too_many_arguments)]
pub(crate) fn graph(
    units: &[&Parsed],
    sources: &[&str],
    paths: &[String],
    checked: &[Checked],
    methods: &std::collections::BTreeMap<String, crate::check::MethodCalls>,
    stored: &std::collections::BTreeMap<String, crate::check::StoredCode>,
    own: &Ledger,
    library: &Ledger,
) -> recursion::RecGraph {
    recursion::recursion_graph(
        &units.iter().map(|u| &u.program).collect::<Vec<_>>(),
        &units.iter().map(|u| &u.interner).collect::<Vec<_>>(),
        sources,
        paths,
        &checked.iter().map(|c| &c.facts).collect::<Vec<_>>(),
        methods,
        stored,
        own,
        library,
        &mut |file: i64, e: &crate::ast::Expr| {
            crate::emit::literal_expressions(units[file as usize], e)
        },
    )
}

/// **The two reports over one package**, a text for each file: of `units`,
/// their `sources` and `paths`, each checked against `own`. A report not
/// asked for is empty.
pub fn reports(
    units: &[&Parsed],
    sources: &[&str],
    paths: &[String],
    checked: &[Checked],
    own: &Ledger,
    library: &Ledger,
    [terminates, stack]: [bool; 2],
) -> [Vec<String>; 2] {
    let methods = checked
        .iter()
        .flat_map(|c| c.methods.iter().map(|(k, v)| (k.clone(), v.clone())))
        .collect();
    let stored = nikaia_compiler::ledger_items::ledger_items_stored(
        &mut checked
            .iter()
            .map(|c| c.stored_code.clone())
            .collect::<Vec<_>>(),
    );
    let graph = graph(
        units, sources, paths, checked, &methods, &stored, own, library,
    );
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|at| std::cmp::Reverse(units[*at].program.items.len()));
    let proven = crate::proofs::in_parallel(&order, None, |at| {
        let beside: Vec<&Parsed> = units
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| *other)
            .collect();
        let published = crate::prove::with_published(own, &checked[at].facts.published);
        let found = crate::bounds::proven_measured(
            units[at],
            &beside,
            &checked[at].facts,
            &[&published, library],
            &recursion::recursion_asked(&graph, own, at as i64, terminates),
        );
        (found.measures, found.ended)
    });
    let (levels, ended): (Vec<_>, Vec<_>) = proven.into_iter().unzip();
    [
        match terminates {
            true => recursion::recursion_terminates_report(&graph, &levels, &ended, own),
            false => Vec::new(),
        },
        match stack {
            true => nikaia_compiler::recursion_stack::recursion_stack_report(&graph, &levels, own),
            false => Vec::new(),
        },
    ]
}
