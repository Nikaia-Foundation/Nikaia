#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/type_rules.rs
//
// **A type's rule, an `assert` after a struct's fields**
// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md)), written out right
// after parsing as the `assert`s it means. The rewrite is Nikaia
// (`crates/nikaia-compiler/src/type_rules.nika`, ADR-294, #125, R-3): every
// literal of the type checked where it is built (D2), a method that changes
// its receiver checking the rule where it leaves (D2), and the rule given at
// each function's entry (D3). This module is the adapter: it hands the parsed
// tree to the lowered functions, raises their refusal as `NK1288`, and reads a
// rule again in another file with the Rust parser ([`across_files`]).

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{Expr, NodeId, Span};
use crate::parser::Parsed;
use nikaia_compiler::type_rules::{self as tr, TrDeclared, TrRuled};

type Ruled = TrRuled;

/// Writes every rule of the file's structs out as its `assert`s; `NK1288`
/// for a rule that is not one.
pub(crate) fn expand(parsed: &mut Parsed) -> anyhow::Result<()> {
    let interner = parsed.interner.clone();
    let spans = parsed.expr_spans.clone();
    let refusal = tr::tr_expand(
        &interner,
        &mut |s| interner.intern_string(s),
        &mut renew,
        &mut parsed.program.items,
        &spans,
    );
    match refusal {
        Some(refusal) => Err(refused(refusal.span, refusal.head, &refusal.help)),
        None => Ok(()),
    }
}

fn refused(span: Span, head: String, help: &str) -> anyhow::Error {
    let finding = nikaia_compiler::check_state::CheckFinding {
        severity: nikaia_compiler::check_state::CheckSeverity::Error,
        span,
        code: "NK1288".to_text(),
        message: head.clone(),
        notes: Vec::new(),
        help: Some(help.to_text()),
        labels: vec![nikaia_compiler::check_state::CheckLabel {
            span,
            word: String::new(),
            text: String::new(),
            main: true,
        }],

        edit: None,
    };
    crate::diagnostics::refuse_finding(finding, format!("NK1288: {head} {help}"))
}

/// An expression copied with a new id.
fn renew(e: &Expr) -> Expr {
    let mut copy = e.clone();
    crate::ast::set_id(&mut copy, NodeId::fresh());
    copy
}

/// **A package of several files keeps a rule as a fact only where no other
/// file can break it** (D3). The rules are written out one file at a time
/// ([`expand`]), so here a literal of a type another file declares is checked
/// as one in the type's own file is (D2), its rules read again in the file
/// that builds it, and a method of the type that changes `self` in another
/// file holds the rule where it leaves (#4685); a field of it written, set by
/// a `with` or handed on there, each as `tr_changed_outside` reads them, takes the type's rule out of the facts at
/// every entry of the package; a field of that name counts only where the
/// type's rules read it (`TrDeclared::read`). Every other type's rule is a
/// fact in the package's other files too (`tr_give_across`, #4617).
///
/// **Another package cannot break it unchecked** (#714): a consumer holds a
/// write to a `pub` field, a literal and a `with` copy of the type to the
/// rule its ledger publishes, proved or checked there
/// (`prover_walk.nika`, `prover_rule_kept`), so an open type's rule stays a
/// fact in its own package - unless it reads a `pub` field beyond what the
/// consumer checks: a list's items, a float (`TrDeclared::open`).
pub(crate) fn across_files(files: &mut [(&mut Parsed, &str)]) {
    let declared: Vec<BTreeMap<String, TrDeclared>> = files
        .iter()
        .map(|(file, source)| {
            tr::tr_declared_rules(&file.interner, &file.program.items, &mut |span| {
                source
                    .get(span.start as usize..span.end as usize)
                    .unwrap_or_default()
                    .to_text()
            })
        })
        .collect();
    if declared.iter().all(BTreeMap::is_empty) {
        return;
    }
    let mut changed: BTreeSet<String> = declared
        .iter()
        .flat_map(|types| {
            types
                .iter()
                .filter(|(_, d)| d.open)
                .map(|(name, _)| name.clone())
        })
        .collect();
    let mut package = tr::tr_package();
    for (file, _) in files.iter() {
        tr::tr_package_reads(&file.interner, &file.program.items, &mut package);
    }
    for ((file, _), types) in files.iter().zip(&declared) {
        tr::tr_package_adds(
            &file.interner,
            &rules_of(file, types.iter()),
            &file.program.items,
            &mut package,
        );
    }
    let mut foreign_rules: Vec<BTreeMap<String, Ruled>> = Vec::new();
    for (at, (file, _)) in files.iter_mut().enumerate() {
        let foreign: BTreeMap<String, &TrDeclared> = declared
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .flat_map(|(_, types)| types.iter().map(|(name, d)| (name.clone(), d)))
            .collect();
        if foreign.is_empty() {
            foreign_rules.push(BTreeMap::new());
            continue;
        }
        let interner = file.interner.clone();
        let fields: BTreeMap<String, BTreeSet<String>> = foreign
            .iter()
            .map(|(name, d)| (name.clone(), d.read.clone()))
            .collect();
        let ruled = rules_of(file, foreign.iter().map(|(name, d)| (name, *d)));
        let followed: BTreeSet<String> = foreign
            .iter()
            .filter(|(_, d)| d.followed)
            .map(|(name, _)| name.clone())
            .collect();
        changed.extend(tr::tr_changed_outside(
            &interner,
            &fields,
            &followed,
            &package,
            &file.program.items,
        ));
        changed.extend(tr::tr_built_elsewhere(
            &interner,
            &fields,
            &ruled,
            &file.program.items,
        ));
        let spans = file.expr_spans.clone();
        tr::tr_check_literals_in(
            &interner,
            &mut |s| interner.intern_string(s),
            &mut renew,
            &ruled,
            &spans,
            &mut file.program.items,
        );
        foreign_rules.push(ruled);
    }
    // What a file handed to a function of another file is decided here, for
    // the type's own file too, which took it for a read.
    changed.extend(package.changed.iter().cloned());
    package.changed.extend(changed.iter().cloned());
    for ((file, _), ruled) in files.iter_mut().zip(&foreign_rules) {
        let interner = file.interner.clone();
        let spans = file.expr_spans.clone();
        tr::tr_give_across(
            &interner,
            &mut |s| interner.intern_string(s),
            &mut renew,
            ruled,
            &package,
            &spans,
            &mut file.program.items,
        );
    }
    if changed.is_empty() {
        return;
    }
    for (file, _) in files.iter_mut() {
        let interner = file.interner.clone();
        tr::tr_drop_given(
            &interner,
            &mut |s| interner.intern_string(s),
            &mut renew,
            &changed,
            &mut file.program.items,
        );
    }
}

/// The rules of `types` that read as rules in `file`, by type.
fn rules_of<'a>(
    file: &Parsed,
    types: impl Iterator<Item = (&'a String, &'a TrDeclared)>,
) -> BTreeMap<String, Ruled> {
    types
        .filter_map(|(name, d)| Some((name.clone(), read_again(file, name, d)?)))
        .collect()
}

/// A type's rules read again in `file`, with its words: `None` where one
/// does not read as a rule, and a literal of the type is then not checked.
fn read_again(file: &Parsed, type_name: &str, declared: &TrDeclared) -> Option<Ruled> {
    let interner = &file.interner;
    let mut rules = Vec::new();
    for text in &declared.rules {
        let rule = file.read_expression(text).ok()?;
        rules.push(tr::tr_a_rule(interner, &rule, Span::new(0, 0))?);
    }
    Some(Ruled {
        binding: interner.intern_string(&tr::tr_binding_of(type_name, &declared.fields)),
        fields: declared.fields.clone(),
        rules,
    })
}
