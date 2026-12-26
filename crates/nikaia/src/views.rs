#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/views.rs
//
// Where a naked view parameter's view ends up - `NK2302`.
//
// **Written in Nikaia** (`tools/views.nika`, #125): a view parameter a
// function stores - into a field of its subject, into a struct it builds, into
// its result or a task - is refused where nothing names the buffer it points
// into, and written as a view of the subject's (or a struct parameter's)
// buffer where something does (ADR-tether-v1 D1). The reasoning, the four places
// the reach stops and why the walk errs the way it does are in that file.
// What stays here is the one question a walk of the tree cannot answer -
// whether a `let`'s value is a buffer of its own (`contracts::tether`,
// ADR-tether-v1) - and the map `contracts::keeps` reads.

use std::collections::{HashMap, HashSet};

use winnow_grammar::Symbol as Ident;

use crate::ast::Expr;
use crate::check::Finding;
use crate::contracts::Ledger;
use crate::parser::Parsed;

pub use nikaia_compiler::views::{Destination, Stored};

/// Every naked view parameter in this unit whose view is stored.
pub fn analyse(parsed: &Parsed, own: &Ledger, library: &Ledger) -> Vec<Stored> {
    nikaia_compiler::views::views_stored(
        &asked(parsed, own, library),
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// The refusals: every stored naked view whose destination names no buffer.
pub fn check(parsed: &Parsed, own: &Ledger, library: &Ledger, lets: &LetTypes) -> Vec<Finding> {
    nikaia_compiler::views::views_checked(
        &asked(parsed, own, library),
        lets,
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
    .into_iter()
    .map(crate::traits::from_nikaia)
    .collect()
}

/// `check` with the package's `ResultPackage` made once by the caller (#2685).
pub fn check_in(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    package: &nikaia_compiler::views::ResultPackage,
    lets: &LetTypes,
) -> Vec<Finding> {
    nikaia_compiler::views::views_checked_in(
        &asked(parsed, own, library),
        package,
        lets,
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
    .into_iter()
    .map(crate::traits::from_nikaia)
    .collect()
}

/// What each function's result points into (ADR-tether-v1 D25, `tools/views.nika`),
/// by ledger key: the ledger's `ref(..)`.
pub fn result_sources(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
) -> Vec<nikaia_compiler::views::ResultSource> {
    nikaia_compiler::views::result_sources(
        &asked(parsed, own, library),
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// What each body's result points into whatever its `from` says
/// (ADR-views-v5 D8, `tools/views.nika`): what `check_result_from` holds a
/// written `from` against.
pub fn result_sources_inferred(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
) -> Vec<nikaia_compiler::views::ResultSource> {
    nikaia_compiler::views::result_sources_inferred(
        &asked(parsed, own, library),
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// `result_sources_inferred` with the package's part made once by the caller
/// (#2685).
pub fn result_sources_inferred_in(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    package: &nikaia_compiler::views::ResultPackage,
    lets: &LetTypes,
) -> Vec<nikaia_compiler::views::ResultSource> {
    nikaia_compiler::views::result_sources_inferred_in(
        &asked(parsed, own, library),
        package,
        lets,
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// What every unit of the package reads alike in the rounds that write the
/// result sources (#1277, `tools/views.nika`): made once per round set.
pub fn result_package(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
) -> nikaia_compiler::views::ResultPackage {
    nikaia_compiler::views::result_package(&asked(parsed, own, library))
}

/// `result_sources` with the package's part made once by the caller.
pub fn result_sources_in(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    package: &nikaia_compiler::views::ResultPackage,
    lets: &LetTypes,
) -> Vec<nikaia_compiler::views::ResultSource> {
    nikaia_compiler::views::result_sources_in(
        &asked(parsed, own, library),
        package,
        lets,
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// `places_stored` with the package's part made once by the caller.
pub fn places_stored_in(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    package: &nikaia_compiler::views::ResultPackage,
    lets: &LetTypes,
) -> Vec<nikaia_compiler::views::PlacesStored> {
    nikaia_compiler::views::places_stored_in(
        &asked(parsed, own, library),
        package,
        lets,
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// What each function keeps in a `mut` parameter's place (ADR-tether-v1 D27,
/// `tools/views.nika`), by ledger key: `v:s`.
pub fn places_stored(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
) -> Vec<nikaia_compiler::views::PlacesStored> {
    nikaia_compiler::views::places_stored(
        &asked(parsed, own, library),
        &parsed.program.items,
        &mut |value: &Expr| own_buffer(parsed, value, own, library),
    )
}

/// The parameters the emitter writes as views of the subject's buffer, by the
/// byte the method they belong to starts at. `package` is the package's
/// `ResultPackage` where it was made once for its files (#2685).
pub fn carried(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    package: Option<&nikaia_compiler::views::ResultPackage>,
) -> HashMap<usize, HashSet<Ident>> {
    let stored = match package {
        None => analyse(parsed, own, library),
        Some(package) => nikaia_compiler::views::views_stored_in(
            &asked(parsed, own, library),
            package,
            &parsed.program.items,
            &mut |value: &Expr| own_buffer(parsed, value, own, library),
        ),
    };
    let mut out: HashMap<usize, HashSet<Ident>> = HashMap::new();
    // `tools/views.nika` says which names each method carries: the parameter,
    // and the struct parameter that carries it, written over the same buffer.
    for (method, symbol) in nikaia_compiler::views::carrying(&stored) {
        out.entry(method as usize).or_default().insert(symbol);
    }
    out
}

/// **What the check found each untyped `let` binds**, by the let's value
/// (`CheckFacts::let_types`): handed through to `views.nika` unchanged.
pub type LetTypes = std::collections::BTreeMap<i64, nikaia_compiler::ty::Ty>;

fn asked<'a>(
    parsed: &'a Parsed,
    own: &'a Ledger,
    library: &'a Ledger,
) -> nikaia_compiler::views::Asked<'a, 'a, 'a> {
    nikaia_compiler::views::Asked {
        names: &parsed.interner,
        own,
        library,
    }
}

/// **A buffer of its own carries no view of the parameter**
/// ([ADR-tether-v1](../../docs/specification/adr/adr-tether-v1.md)):
/// `fs::read_to_string(path, …)` mentions `path` and hands back a `String` it
/// read, so a view cut from that text is a view of the text.
fn own_buffer(parsed: &Parsed, value: &Expr, own: &Ledger, library: &Ledger) -> bool {
    matches!(
        crate::ledger_columns::tether_makes_a_buffer(parsed, value, own, library),
        nikaia_compiler::tether::Buffer::Named(_)
    )
}
