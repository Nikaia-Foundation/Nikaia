//! **What a declared `String` is below, decided by what flows into it**
//! ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md),
//! [ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md)).
//!
//! [ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D1 made `String` the
//! one text type and its state - borrowed, tethered, owned - the compiler's,
//! *the cheapest state that works, chosen per use*. Below, a declaration has
//! one representation, so for a declared `String` "per use" means: by every
//! value any line of the package puts there. A **position** is every place a
//! program declares `String`: a struct's field, a function's result, a
//! function's parameter, an annotated `let` - and inside each, the element of
//! a list or a set and the key or value of a map (`Vec[String]`,
//! `HashMap[String, i64]`). Three tiers, and each pays only for itself:
//!
//! * **only text of its own** flows in - the ordinary case: it stays `String`,
//!   and nothing about it changes;
//! * **only views** (and literals, which are views of text that lives as long
//!   as the program): it becomes `ref String`, exactly as if the program had
//!   written that, and [ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md)
//!   decides where each buffer lives - in the caller's frame for nothing, with
//!   a handle only where no frame outlives it;
//! * **both**: it becomes `ref String` marked [`crate::ast::Type::either`],
//!   which is `nikaia_std::either_text::EitherText` below. A view is borrowed
//!   and text of its own is owned, **each at its own line**, so no line pays for
//!   another line's kind of text.
//!
//! A position **only literals** (and views of them) flow into is a view of the
//! program's own static text, `&'static str` below: it borrows no buffer, so it
//! carries no lifetime and nothing is copied
//! ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D29). A position
//! literals and text of its own flow into stays `String`, and the literal is
//! built where it stands as before (D4).
//!
//! **What is published may become a view but never both kinds**: a `pub` field
//! of a `pub` struct, and a `pub` function's parameters and result. Their
//! representation leaves with the package, before the programs that use it
//! exist; a view the package itself puts there is in its ledger as
//! `ref String`, and a mixed one would need a type no other package can know
//! to build. There the view is refused as before, saying why
//! ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D25).
//!
//! Run once, right after parsing, so that the checker, every derived column,
//! the ledger and the emitter all read one answer off the types.
//!
//! **All of it is Nikaia** (ADR-294, #125, #4024): the walk and the decision
//! (`text_tiers.nika`), and the nodes it replaces (`text_tiers_write.nika`).
//! What stays here hands a parse to it and takes its answer back.

use crate::parser::Parsed;
use nikaia_compiler::text_tiers_write::{TierBeside, tier_alone, tier_beside, tier_refine};
use nikaia_compiler::ty::{Ledger, MethodIndex, method_index};
use nikaia_std::block::names::String;
use std::collections::BTreeMap;

/// One file alone: nothing beside it.
pub fn refine(parsed: &mut Parsed) {
    let alone = tier_alone(parsed.view());
    refine_with(parsed, &alone);
}

/// **One package's files, each decided against the published fields of all
/// of them** ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D17, D25,
/// #956): a name bound to a literal and kept in a `String` of a struct
/// another file declares is declared `String`. The fields are read before
/// any file is decided, so the answer does not hang on the order. `beneath`
/// is what the methods of the packages it depends on hand back (#4656).
pub fn refine_package(files: &mut [&mut Parsed], beneath: BTreeMap<String, bool>) {
    let read: Vec<&Parsed> = files.iter().map(|parsed| &**parsed).collect();
    let beside = beside_fields(&read, beneath);
    drop(read);
    for parsed in files.iter_mut() {
        refine_with(parsed, &beside);
    }
}

/// What `refine_package` reads of the files (`tier_beside`).
pub fn beside_fields(files: &[&Parsed], beneath: BTreeMap<String, bool>) -> TierBeside {
    let views: Vec<_> = files.iter().map(|parsed| parsed.view()).collect();
    let (library, methods) = std_functions();
    tier_beside(&views, beneath, library, methods)
}

/// What the methods of other packages' files hand back (`tier_beneath_views`).
pub fn beneath_views<'a>(files: impl Iterator<Item = &'a Parsed>) -> BTreeMap<String, bool> {
    let views: Vec<_> = files.map(|parsed| parsed.view()).collect();
    nikaia_compiler::text_tiers::tier_beneath_views(&views)
}

/// `std`'s ledger and its methods by name.
fn std_functions() -> (&'static Ledger, &'static MethodIndex) {
    let library = crate::build_state::std_ledger();
    // Built once: every proved condition is parsed and refined here, and
    // `std`'s ledger never changes, so neither does its index.
    static METHODS: std::sync::OnceLock<MethodIndex> = std::sync::OnceLock::new();
    let methods = METHODS.get_or_init(|| method_index(library));
    (library, methods)
}

/// One file, against the published fields of its package's files
/// (`tier_refine`), with `std`'s ledger.
pub fn refine_with(parsed: &mut Parsed, beside: &TierBeside) {
    let (library, methods) = std_functions();
    let refined = tier_refine(
        &mut parsed.program,
        &parsed.interner,
        &parsed.aliases,
        library,
        methods,
        beside,
    );
    parsed.viewed_arms = refined.viewed_arms;
    parsed.given_pushes = refined.given_pushes;
    parsed.grown_lets = refined.grown_lets;
    parsed.dropped_views = refined.dropped_views;
    parsed.refused_moves = refined.refused_moves;
    if let Some(said) = refined.said {
        parsed.hole_wraps = refined.hole_wraps;
        parsed.text_tiers = said;
    }
    parsed.text_views = refined.views;
}
