#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/view_changes.rs
//
// **What happens to data while a view of it is still used**
// ([ADR-views-v5](../../../docs/specification/adr/adr-views-v5.md) D9; Part I 6.6).
// The walk is Nikaia's (`tools/view_changes.nika`, ADR-294); what is left
// here hands it the unit and a literal's holes, which only the parser reads.

use std::collections::BTreeSet;

use crate::check::Finding;
use crate::contracts::Ledger;
use crate::parser::Parsed;

/// What the lowering does at a give-up: an assignment written as a binding of
/// its own, the `let`s that no longer need `mut`, and the `let`s whose buffer
/// lives in the frame's keep (`tools/view_changes.nika`).
pub type GiveUps = nikaia_compiler::view_changes::VcGiveUps;

/// The positions that are views of their text (ADR-text-positions-v3 D9,
/// #2523): by the first byte of a `let` or a function, each name and text.
pub type Positions = std::collections::BTreeMap<i64, Vec<(String, crate::ast::Expr)>>;

/// The method each call goes to, by its receiver's node (`method_callees`).
pub type Callees = std::collections::BTreeMap<i64, String>;
/// How a call that may change an argument takes each of them (#5153), by the
/// argument's node.
pub type Handed = std::collections::BTreeMap<i64, nikaia_compiler::check_facts::HandedAs>;

/// The refusals (`NK2305`) and the give-ups of one unit.
#[allow(clippy::too_many_arguments)]
pub fn analyse(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    own_methods: &nikaia_compiler::ty::MethodIndex,
    library_methods: &nikaia_compiler::ty::MethodIndex,
    lent: &BTreeSet<i64>,
    coalesced: &BTreeSet<i64>,
    mut_viewed: &BTreeSet<i64>,
    receiver_views: &BTreeSet<i64>,
    view_holders: &BTreeSet<i64>,
    entries: &BTreeSet<i64>,
    read_copies: &BTreeSet<i64>,
    walks: &BTreeSet<i64>,
    cut_gives: &BTreeSet<i64>,
    positions: &Positions,
    lent_fields: &BTreeSet<i64>,
    callees: &Callees,
    lent_args: &BTreeSet<i64>,
    read_ahead: &BTreeSet<i64>,
    copied_views: &BTreeSet<i64>,
    handed_as: &Handed,
    copied: &BTreeSet<i64>,
    taking: &BTreeSet<i64>,
) -> (Vec<Finding>, GiveUps) {
    use nikaia_compiler::view_changes::{VcAsk, vc_analyse};
    let ask = VcAsk {
        names: &parsed.interner,
        aliases: &parsed.aliases,
        items: &parsed.program.items,
        own,
        library,
        own_methods,
        library_methods,
        lent,
        coalesced,
        mut_viewed,
        receiver_views,
        view_holders,
        entries,
        read_copies,
        walks,
        cut_gives,
        positions,
        lent_fields,
        callees,
        lent_args,
        read_ahead,
        copied_views,
        handed_as,
        copied,
        taking,
        refused: &parsed.refused_moves,
        viewed: &parsed.viewed_arms,
    };
    let answer = vc_analyse(&ask, &mut |expr| {
        crate::emit::literal_expressions(parsed, expr)
    });
    (
        answer
            .findings
            .into_iter()
            .map(crate::traits::from_nikaia)
            .collect(),
        answer.give_ups,
    )
}
