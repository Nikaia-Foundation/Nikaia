#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/one_variant.rs
//
// **An enum with exactly one variant is written by its type's name**
// ([ADR-patterns-v1](../../../docs/specification/adr/adr-patterns-v1.md)): `Exit(c)` is
// `Exit::Code(c)`, at the value and in a pattern. The short form is rewritten
// to the long one right after parsing, so the checker, every analysis and the
// lowering only ever see the long form (D1). The rewrite is Nikaia
// (`crates/nikaia-compiler/src/one_variant.nika`, ADR-294, #125); this module
// is the adapter: it hands the parsed tree to `ov_expand` and raises its
// refusal, a short form of an enum with several variants, as `NK1252` (D3).

use crate::parser::Parsed;

/// Rewrites every short form in the file to its long form, or refuses the
/// first one whose enum has several variants (`NK1252`).
pub(crate) fn expand(parsed: &mut Parsed) -> anyhow::Result<()> {
    let interner = parsed.interner.clone();
    let spans = parsed.expr_spans.clone();
    let refusal = nikaia_compiler::one_variant::ov_expand(
        &interner,
        &mut |s| interner.intern_string(s),
        &parsed.aliases,
        crate::build_state::std_ledger(),
        &mut parsed.program.items,
        &spans,
    );
    let Some(refusal) = refusal else {
        return Ok(());
    };
    let (span, head, help) = (refusal.span, refusal.head, refusal.help);
    let finding = nikaia_compiler::check_state::CheckFinding {
        severity: nikaia_compiler::check_state::CheckSeverity::Error,
        span,
        code: "NK1252".to_text(),
        message: head.clone(),
        notes: Vec::new(),
        help: Some(help.clone()),
        labels: vec![nikaia_compiler::check_state::CheckLabel {
            span,
            word: String::new(),
            text: String::new(),
            main: true,
        }],

        edit: None,
    };
    Err(crate::diagnostics::refuse_finding(
        finding,
        format!("NK1252: {head} {help}"),
    ))
}
