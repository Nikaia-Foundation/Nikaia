#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/ast/mod.rs
//
// **The syntax tree is declared in Nikaia** (ADR-294 D6):
// `nikaia-std/src/compiler/ast.nika`, lowered to `ast.rs` beside it. This module
// re-exports it, so every reader keeps writing `crate::ast::Expr`, and adds
// what the compiler needs that the language does not say - the literal
// doors below.

pub use nikaia_std::compiler::ast::*;
pub use nikaia_std::node_id::{FIRST_BUILT, NodeId};

/// The literal that says `-value` where `negative`, else `value`. The parser
/// reads only numbers ADR-285 D19 allows, from `-9223372036854775808` to
/// `18446744073709551615`: a magnitude and a sign.
///
/// A literal the compiler builds takes a fresh id
/// ([ADR-340](../../../docs/specification/adr/adr-340.md) D2); one the parser
/// reads takes its parse-order id ([`numbered_int_literal`]).
pub fn int_literal(value: u64, negative: bool) -> Expr {
    numbered_int_literal(value, negative, crate::ast::NodeId::fresh())
}

/// The literal of `value` and `negative`, with the id `id`: how the parser
/// numbers a literal it reads in parse order, so a refusal at it stands at its
/// own text (#602).
pub fn numbered_int_literal(value: u64, negative: bool, id: NodeId) -> Expr {
    Expr::LitInt {
        value,
        negative,
        id,
    }
}

/// Gives the node a new id: how a clone placed a second time in one tree stops
/// being the same node as the first ([ADR-340](../../../docs/specification/adr/adr-340.md) D2).
pub fn set_id(expr: &mut Expr, id: NodeId) {
    *id_slot(expr) = id;
}

/// The node with `span` on its id, unless a rule inside already put one there
/// ([ADR-383](../../../docs/specification/adr/adr-383.md) D4): what a grammar
/// action does where it knows where the node was read.
pub fn spanned(mut expr: Expr, span: Span) -> Expr {
    let slot = id_slot(&mut expr);
    *slot = slot.at(span.start, span.end);
    expr
}

/// The node's id, to change in place.
fn id_slot(expr: &mut Expr) -> &mut NodeId {
    match expr {
        Expr::LitInt { id: slot, .. }
        | Expr::Match { id: slot, .. }
        | Expr::Range { id: slot, .. }
        | Expr::ListLit { id: slot, .. }
        | Expr::ListRepeat { id: slot, .. }
        | Expr::LitStr { id: slot, .. }
        | Expr::LitInterpolated { id: slot, .. }
        | Expr::If { id: slot, .. }
        | Expr::Call { id: slot, .. }
        | Expr::Spawn { id: slot, .. }
        | Expr::Dsl { id: slot, .. }
        | Expr::MethodCall { id: slot, .. }
        | Expr::Field { id: slot, .. }
        | Expr::StructLit { id: slot, .. }
        | Expr::With { id: slot, .. }
        | Expr::Closure { id: slot, .. }
        | Expr::Unary { id: slot, .. }
        | Expr::Binary { id: slot, .. }
        | Expr::SafeField { id: slot, .. }
        | Expr::SafeMethod { id: slot, .. }
        | Expr::Index { id: slot, .. }
        | Expr::Cast { id: slot, .. }
        | Expr::Coalesce { id: slot, .. }
        | Expr::Asm { id: slot, .. }
        | Expr::TryCatch { id: slot, .. }
        | Expr::Tuple(_, slot)
        | Expr::LitChar(_, slot)
        | Expr::LitBool(_, slot)
        | Expr::Variable(_, slot)
        | Expr::Block(_, slot)
        | Expr::Overlap(_, slot)
        | Expr::Select(_, slot, _, _, _, _)
        | Expr::Path(_, slot)
        | Expr::Try(_, slot)
        | Expr::Async(_, slot, _, _)
        | Expr::AsyncGroup(_, slot, _, _, _)
        | Expr::Throw(_, slot)
        | Expr::Return(_, slot)
        | Expr::LitFloat(_, slot)
        | Expr::Unsafe(_, slot)
        | Expr::LitNull(slot)
        | Expr::TypeArgument(_, slot)
        | Expr::Break(slot)
        | Expr::Continue(slot) => slot,
    }
}
