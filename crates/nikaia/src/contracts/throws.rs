//! Kap 7.1: which errors can leave a function.
//!
//! `throws` in the source says *that* a function can fail. Which errors is a
//! question about its body and about everything its body reaches, so it is
//! derived here rather than written down — the argument of
//! [ADR-005](../../../../docs/specification/adr/adr-005.md) D3, applied to the
//! second kind of contract in
//! [ADR-023](../../../../docs/specification/adr/adr-023.md) D1.
//!
//! This is [`super::sync`]'s walk with the lattice turned around. `sync` is a
//! **greatest** fixpoint over a boolean: everyone starts pure and loses the
//! claim on contact with something that pauses. An error set is a **least**
//! fixpoint: everyone starts with what they throw themselves, and grows by what
//! their callees throw, until nothing changes. Mutual recursion terminates for
//! the same reason it does there — the sets only grow, and there are finitely
//! many names to grow by.
//!
//! The call resolution is `sync`'s, not a second one. ADR-288 recorded what the
//! alternative costs: two analyses that have to agree about what `stats.add(5)`
//! goes to, and eventually do not. That includes the **method** half of it: the
//! type checker resolves a receiver and both walks read its answer, so
//! `a.add(v)` in ADR-288's `HashMap[&str, Stats]` chain reaches `Stats::add`
//! here for the same reason it reaches it in [`super::sync`]. Before that this
//! file answered every method call with `"?"` - fail-closed and therefore not a
//! bug, but a set that said "something I cannot name" about a call the compiler
//! had already named.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::{BTreeMap, BTreeSet};

use super::sync::{Reached, reached};
use super::{Ledger, UNNAMED_ERROR};
use crate::ast::Expr;
use crate::check::MethodCalls;
use crate::parser::Parsed;
use nikaia_compiler::throws as nika;

/// Give every `throws` function of this package its `fails_with`.
///
/// **The walk, the graph, the places, the fixpoint and the answer written
/// into the ledger are Nikaia** (`compiler/throws.nika`, #125, ADR-100 D7).
/// What stays here is handing in each unit with what one expression reaches
/// (`sync`'s single answer, ADR-288, read from the Rust `Parsed`) and what a
/// task contributes. A callee the graph does not hold still has the set the
/// ledger gives it (ADR-grammar-actions-v1 D6).
pub fn infer(
    ledger: &mut Ledger,
    units: &[&Parsed],
    library: &Ledger,
    resolved: &BTreeMap<String, MethodCalls>,
    stored: &BTreeMap<String, crate::check::StoredCode>,
    checked: &[crate::check::Checked],
) {
    let mut graph = nika::throws_graph(ledger, library, resolved);
    let fatal = graph.fatal.clone();
    let places = nika::throws_places(ledger, library, &mut stored.clone(), &mut graph);
    for (at, parsed) in units.iter().copied().enumerate() {
        let own: &Ledger = ledger;
        let facts = super::panics::task_facts(checked.get(at).map(|c| &c.facts));
        let empty = BTreeMap::new();
        let thrown = checked.get(at).map_or(&empty, |c| &c.facts.thrown_types);
        nika::unit_throws(
            &parsed.program,
            &parsed.interner,
            &mut |expr: &Expr| crate::emit::literal_expressions(parsed, expr),
            &mut |expr: &Expr| match expr {
                // **A task's crash, where the task can panic** (ADR-async-v7
                // D35): the walk is `tools/panics.nika`'s.
                Expr::Async(task, _, _, _, _) => crashed(parsed, task, &facts, own, library),
                _ => contribution(parsed, expr, own, library, &fatal, thrown),
            },
            own,
            library,
            super::raw_sinks_are_warn(),
            &mut graph,
        );
    }
    nika::throws_record(ledger, &graph, &places);
}

/// What `async e` contributes: `task::Crashed` where its task can panic,
/// `task::OverBudget` where it builds in its block, nothing otherwise.
fn crashed(
    parsed: &Parsed,
    task: &Expr,
    facts: &nikaia_compiler::panics::PanicFacts,
    own: &Ledger,
    library: &Ledger,
) -> nikaia_compiler::throws::Contribution {
    let can = nikaia_compiler::panics::panics_of_task(
        task,
        &parsed.program.items,
        &parsed.interner,
        &mut |expr: &Expr| crate::emit::literal_expressions(parsed, expr),
        facts,
        own,
        library,
    );
    // **A task with a site in its block can run over it** (ADR-327 D13).
    let places = nikaia_compiler::panics::places_of_task(
        task,
        &parsed.program.items,
        &parsed.interner,
        &mut |expr: &Expr| crate::emit::literal_expressions(parsed, expr),
        facts,
        own,
        library,
    );
    let mut errors = Vec::new();
    if can {
        errors.push("task::Crashed".to_text());
    }
    if places {
        errors.push("task::OverBudget".to_text());
    }
    nikaia_compiler::throws::Contribution {
        call: None,
        given: Vec::new(),
        errors,
        fatal: Vec::new(),
        result: None,
    }
}

fn contribution(
    parsed: &Parsed,
    expr: &Expr,
    own: &Ledger,
    library: &Ledger,
    fatal: &BTreeSet<String>,
    thrown: &BTreeMap<i64, String>,
) -> nikaia_compiler::throws::Contribution {
    let mut given = Vec::new();
    let reach = reached(parsed, expr, own, library);
    let callee = match &reach {
        Some(Reached::Own(name)) => own.functions.get(name),
        Some(Reached::Library { key, .. }) => library.functions.get(key),
        _ => None,
    };
    let result = callee
        .and_then(|contract| contract.signature.as_ref())
        .and_then(|signature| signature.result.as_ref())
        .map(|ty| ty.text())
        // **A value no call made raises the type the checker gave it**
        // (Part I 7.1, #3478): `throw e` after `let e = Bad { .. }`.
        .or_else(|| thrown.get(&(crate::ast::id_of(expr) as i64)).cloned());
    let (call, errors) = match reach {
        Some(Reached::Own(name)) => (Some(name), Vec::new()),
        Some(Reached::Library { key, .. }) => (
            None,
            library
                .functions
                .get(&key)
                .map(|contract| from_given(parsed, expr, contract, own, library, &mut given))
                .unwrap_or_default(),
        ),
        // **A call by a name of this function is the place that name is**
        // (ADR-351 D1, D4), where the checker saw one; `@name` asks.
        Some(Reached::Opaque(Some(name))) => (Some(format!("@{name}")), Vec::new()),
        Some(Reached::Opaque(None)) => (None, vec![UNNAMED_ERROR.to_text()]),
        Some(Reached::Method) | None => (None, Vec::new()),
    };
    let fatal = errors
        .iter()
        .filter(|e| fatal.contains(*e))
        .cloned()
        .collect();
    nikaia_compiler::throws::Contribution {
        call,
        given,
        errors,
        fatal,
        result,
    }
}

/// **A library's `from(p)` is what this call hands `p`** (ADR-351 D4): a
/// function of this package named there is called by the library (into
/// `given`), one of a library brings its ledger's set; anything else is code
/// this walk does not see, `?`.
fn from_given(
    parsed: &Parsed,
    expr: &Expr,
    contract: &nikaia_compiler::ty::FnContract,
    own: &Ledger,
    library: &Ledger,
    given: &mut Vec<String>,
) -> Vec<String> {
    let args: &[Expr] = match expr {
        Expr::Call { args, .. } => args,
        _ => &[],
    };
    let params: Vec<&str> = contract
        .signature
        .as_ref()
        .map(|s| s.params.iter().map(|(p, _)| p.as_str()).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    for error in &contract.fails_with {
        if !nika::throws_given(error) {
            out.push(error.clone());
            continue;
        }
        let param = &error["from(".len()..error.len() - 1];
        let arg = params
            .iter()
            .position(|p| *p == param)
            .and_then(|i| args.get(i));
        let named = match arg {
            Some(Expr::Variable(name, _)) => Some(parsed.interner.resolve(*name).to_text()),
            _ => None,
        };
        match named {
            Some(name) if own.functions.contains_key(&name) => given.push(name),
            Some(name) if library.functions.contains_key(&name) => {
                out.extend(library.functions[&name].fails_with.iter().cloned())
            }
            _ => out.push(UNNAMED_ERROR.to_text()),
        }
    }
    out
}

/// The type a `throw` raises: `tools/throws.nika` answers it (#125).
pub(crate) fn error_type(parsed: &Parsed, thrown: &Expr) -> Option<String> {
    nikaia_compiler::throws::error_type(&parsed.interner, thrown)
}
