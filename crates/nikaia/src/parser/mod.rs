#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/parser/mod.rs
use crate::ast;
use anyhow::Result;
use winnow::Parser;
use winnow::stream::{LocatingSlice, Location};
use winnow_grammar::error::ParseError;
use winnow_grammar::{InternerContext, ParseContext, ParseInput, StateOf, Symbol, grammar};

/// **The words this language keeps for itself** (ADR-298): `tools/parse_errors.nika`'s.
pub use nikaia_compiler::parse_errors::RESERVED_WORDS;

/// What the grammar's actions build the tree with - the postfix steps and the folds of
/// a head and its tails - is `tools/tree_build.nika`'s (ADR-294, #125).
pub use nikaia_compiler::tree_build::{
    Postfix, bracket_arguments, counted_pattern, delimited_pattern, flat_shape, fold_binary,
    fold_casts, fold_postfix, grouped, guarded, lambda, marked_names, params_of, split_mut,
    unpacked,
};

/// A lambda's parameter: written `mut`, its name, and - for a tuple pattern -
/// the names and shape the pattern binds and where it stands (ADR-patterns-v1) - and
/// the type written after it (Part I 5.3, #2950).
type LambdaParam = (
    bool,
    Symbol,
    Option<((Vec<Symbol>, Vec<i64>), ast::Span)>,
    Option<ast::Type>,
);

/// What the whitespace skip has seen: where it ended, whether it held a line
/// break, and the run of `///` lines in it.
///
/// **The grammar's one piece of state, and both things in it are there for the
/// same reason.** The generator skips the implicit whitespace *before* an
/// alternative is tried, so by the time a rule runs, what stood in front of it
/// is consumed and gone - and a PEG only looks ahead. A `[` at the start of a
/// line is a list literal and not an index
/// ([ADR-135](../../../docs/specification/adr/adr-135.md) D3); a run of `///`
/// before an item is that item's documentation
/// ([ADR-307](../../../docs/specification/adr/adr-307.md) D4). Neither
/// question can be asked of the input that is left.
///
/// The state and its rules (idempotent, by position, which is what
/// backtracking asks) are `tools/parser_leaves.nika`'s `PrTrivia`; this keeps
/// what holds the tree's types.
#[derive(Clone, Debug)]
pub struct Trivia {
    /// Runs, doc lines and comments (Nikaia).
    core: nikaia_compiler::parser_leaves::PrTrivia,
    /// The byte after the last `;` a statement read.
    semi_end: usize,
    /// Where a `mut` stood in front of one name of a lambda's tuple pattern
    /// (`NK1307`, ADR-views-v5 D24): the first one is refused. A `let`'s and
    /// a `for`'s take it (section 6, #1133).
    mut_name: Option<usize>,
    /// Where an `async` stood before a `let`, a loop or a function's
    /// declaration, and which word followed it (`NK2115`, ADR-async-v7 D5):
    /// the first one is refused.
    misplaced_async: Option<(usize, &'static str)>,
    /// Where a `limit:` stood on a form that starts one task (`NK2112`,
    /// ADR-async-v7 D15): the first one is refused.
    one_task_limit: Option<usize>,
}

impl Default for Trivia {
    fn default() -> Self {
        Trivia {
            core: nikaia_compiler::parser_leaves::pr_trivia(),
            semi_end: 0,
            mut_name: None,
            misplaced_async: None,
            one_task_limit: None,
        }
    }
}

impl Trivia {
    /// The span a rule read, less the trivia the skip ran over at its end:
    /// what the rule puts on its node's id ([`ast::spanned`], ADR-383 D4).
    pub fn cut(&self, span: std::ops::Range<usize>) -> ast::Span {
        let end = self.core.cut(span.start as i64, span.end as i64) as usize;
        ast::Span::from(span.start..end)
    }

    /// A `mut` stood at this byte in front of one name of a lambda's tuple
    /// pattern.
    fn a_mut_name(&mut self, at: usize) {
        self.mut_name = Some(self.mut_name.map_or(at, |first| first.min(at)));
    }

    /// An `async` stood at this byte before `word`: `let`, `for`, `while`
    /// or `fn` of a declaration.
    fn a_misplaced_async(&mut self, at: usize, word: &'static str) {
        if self.misplaced_async.is_none_or(|(first, _)| at < first) {
            self.misplaced_async = Some((at, word));
        }
    }

    /// A `limit:` stood at this byte on a form that starts one task.
    fn a_one_task_limit(&mut self, at: usize) {
        self.one_task_limit = Some(self.one_task_limit.map_or(at, |first| first.min(at)));
    }

    /// A `;` stood at this byte.
    fn semi(&mut self, at: usize) {
        self.semi_end = at + 1;
    }

    /// Whether a statement may start at this byte: it begins a line, or
    /// follows a `;` (Part I 3.1).
    fn may_begin_statement(&self, at: usize) -> bool {
        let after_semi = self.semi_end == at
            || (self.core.end == at as i64 && self.core.trivia_start == self.semi_end as i64);
        self.core.began_a_line(at as i64) || after_semi
    }

    /// Record a run of trivia.
    fn ran(&mut self, at: std::ops::Range<usize>, newline: bool) {
        self.core.ran(at.start as i64, at.end as i64, newline);
    }

    /// One `//...` comment; `body` is what stands after the two slashes.
    fn comment(&mut self, at: std::ops::Range<usize>, body: &str) {
        self.core.comment(at.start as i64, at.end as i64, body);
    }

    /// The documentation standing immediately before the item at this byte.
    fn doc_at(&self, at: usize) -> Option<String> {
        self.core.doc_at(at as i64)
    }

    /// A `/* ... */` comment.
    fn block_comment(&mut self, at: std::ops::Range<usize>) {
        self.core.block_comment(at.start as i64, at.end as i64);
    }

    /// Whether the token at this byte is the first thing on its line.
    fn began_a_line(&self, at: usize) -> bool {
        self.core.began_a_line(at as i64)
    }
}

/// The documentation standing in front of the item about to be parsed
/// ([ADR-307](../../../docs/specification/adr/adr-307.md) D4).
///
/// Written by hand and called **first in the rule** rather than read in its
/// action, because the two are different moments: by the time an item's action
/// runs, the whitespace skip has been over the item's whole body and what it
/// recorded is the trivia inside it. This consumes nothing and asks at the one
/// position where the question has an answer.
fn doc_here<'a, S>(i: &mut ParseInput<'a, S>) -> Result<Option<String>, ParseError>
where
    S: Clone + std::fmt::Debug + StateOf<Trivia>,
{
    let at = i.current_token_start();
    Ok(StateOf::<Trivia>::state(&mut i.state.user_state).doc_at(at))
}

/// A token that is **not** the first thing on its line
/// ([ADR-135](../../../docs/specification/adr/adr-135.md) D3).
///
/// Written by hand because the question is about what is *behind* the position
/// and a PEG only looks ahead: the grammar records the whitespace it skips
/// ([`Trivia`]) and this reads it back. It consumes nothing.
fn same_line<'a, S>(i: &mut ParseInput<'a, S>) -> Result<(), ParseError>
where
    S: Clone + std::fmt::Debug + StateOf<Trivia>,
{
    let at = i.current_token_start();
    match StateOf::<Trivia>::state(&mut i.state.user_state).began_a_line(at) {
        true => Err(ParseError::from_input(i)),
        false => Ok(()),
    }
}

/// A token that **is** the first thing on its line: a statement begins a line
/// (Part I 3.1). Consumes nothing; the opposite of [`same_line`].
fn new_line<'a, S>(i: &mut ParseInput<'a, S>) -> Result<(), ParseError>
where
    S: Clone + std::fmt::Debug + StateOf<Trivia>,
{
    let at = i.current_token_start();
    match StateOf::<Trivia>::state(&mut i.state.user_state).may_begin_statement(at) {
        true => Ok(()),
        false => Err(ParseError::from_input(i)),
    }
}

/// The characters in front of the caret that a number, a scale or an exponent
/// can be made of - what `tools/parse_numbers.nika` is handed.
fn number_prefix(bytes: &[u8]) -> String {
    let mut end = 0;
    while end < bytes.len() {
        let c = bytes[end];
        let sign_of_exponent = (c == b'+' || c == b'-') && end > 0 && bytes[end - 1] == b'E';
        let leading_sign = c == b'-' && end == 0;
        if !(c.is_ascii_alphanumeric()
            || c == b'_'
            || c == b'.'
            || sign_of_exponent
            || leading_sign)
        {
            break;
        }
        end += 1;
    }
    String::from_utf8_lossy(&bytes[..end])
}

/// **What may not follow a float's digits**
/// ([ADR-322](../../../docs/specification/adr/adr-322.md)): a scale, which
/// stands on a whole number, and an exponent written `E`. Consumes nothing
/// when neither is there. The words are `tools/parse_numbers.nika`'s.
fn float_end<'a, S>(i: &mut ParseInput<'a, S>) -> Result<(), ParseError>
where
    S: Clone + std::fmt::Debug,
{
    let text = number_prefix(winnow::stream::AsBStr::as_bstr(i));
    match nikaia_compiler::parse_numbers::float_end(&text) {
        Some(message) => Err(ParseError::from_input(i)
            .with_message(message)
            .with_priority(winnow_grammar::error::PRIO_STRUCTURAL)),
        None => Ok(()),
    }
}

/// Part I 2.2's number, in the four spellings
/// ([ADR-285](../../../docs/specification/adr/adr-285.md) D16): `255`,
/// `1_000_000`, `0xFF`, `0b1010` and `0o17`.
///
/// **Written by hand for two reasons.** The grammar's character classes are
/// `digit` and `any`, so *a binary digit* and *a hexadecimal digit* have no
/// spelling in it; and a number that does not fit has to be **refused**, which
/// an action cannot do — it used to `unwrap` a failed `parse`, so
/// `99999999999999999999` took this compiler down rather than the program.
///
/// **The separator is not in the value** (D3): what comes back is the number,
/// and `1_000` is `1000` to everything downstream including a diagnostic's
/// text. **The radix is a spelling** (D2): `0xFF` is `255` and takes the first
/// type that holds it, exactly as `255` does
/// ([ADR-285](../../../docs/specification/adr/adr-285.md)).
fn number_lit<'a, S>(i: &mut ParseInput<'a, S>) -> Result<(u64, bool), ParseError>
where
    S: Clone + std::fmt::Debug,
{
    number_at(i, false)
}

/// **A number with its `-` in front of it**, where the sign is written directly
/// against the digits.
///
/// One number in the range has no other spelling: `-9223372036854775808` is
/// `i64::MIN`, and as a **negation of a positive literal** its digits are
/// `9223372036854775808`, which no `i64` holds — so the parser refused a number
/// that is in the type. Every other number in the range was writable, which is
/// what made this a completeness item rather than a blocker.
///
/// **Only where it sits directly in front of one**, which is the whole of the
/// rule: the `-` and the first digit are adjacent bytes here, because the
/// generator has already skipped the trivia in front of this rule and skips none
/// inside it. `- 5` and `-x` are the unary operator they always were, and
/// `a - 5` never reaches this at all — a binary operator is matched by the rule
/// that wrote it, not by the operand's.
fn negative_number_lit<'a, S>(i: &mut ParseInput<'a, S>) -> Result<(u64, bool), ParseError>
where
    S: Clone + std::fmt::Debug,
{
    number_at(i, true)
}

/// The two above, which differ in one byte at the front. What a number is,
/// and every way it is refused, is `tools/parse_numbers.nika`; this hands it
/// the characters and moves the caret to where it says.
fn number_at<'a, S>(i: &mut ParseInput<'a, S>, signed: bool) -> Result<(u64, bool), ParseError>
where
    S: Clone + std::fmt::Debug,
{
    use nikaia_compiler::parse_numbers::Number;
    let text = number_prefix(winnow::stream::AsBStr::as_bstr(i));
    match nikaia_compiler::parse_numbers::number_at(&text, signed) {
        Number::Not => Err(ParseError::from_input(i).add_expected("digits")),
        Number::Taken {
            magnitude,
            negative,
            consumed,
        } => {
            let _ = winnow::stream::Stream::next_slice(i, consumed as usize);
            Ok((magnitude, negative))
        }
        Number::Refused { message, consumed } => {
            // **The caret goes on the character that is wrong**: a
            // diagnostic is ranked by how far the parse got.
            let _ = winnow::stream::Stream::next_slice(i, consumed as usize);
            Err(ParseError::from_input(i)
                .with_message(message)
                .with_priority(winnow_grammar::error::PRIO_STRUCTURAL))
        }
    }
}

// --- Public API ---

/// Which option of `members[T](...; null: f, unknown: f, name: f)` a pair
/// sets (ADR-grammar-typed-read-v2 D4).
/// One entry of a trait's or an impl's body: a method, or an associated type
/// ([ADR-associated-types-v1](../../../../docs/specification/adr/adr-associated-types-v1.md)
/// D1, D2).
enum BodyEntry<M, T> {
    Method(M),
    Type(T),
}

/// Splits a body's entries into its methods and its associated types.
fn body_entries<M, T>(entries: Vec<BodyEntry<M, T>>) -> (Vec<M>, Vec<T>) {
    let mut methods = Vec::new();
    let mut types = Vec::new();
    for entry in entries {
        match entry {
            BodyEntry::Method(m) => methods.push(m),
            BodyEntry::Type(t) => types.push(t),
        }
    }
    (methods, types)
}

/// One argument of a bound's brackets: a type, or an associated type fixed
/// by name (ADR-associated-types-v1 D4).
type BoundArg = (Option<ast::Type>, Option<ast::FixedType>);

enum MembersOption {
    Null(ast::Spanned<ast::Pattern>),
    Unknown(ast::Spanned<ast::Pattern>),
    Name(Symbol),
}

/// A rule `members` is given by its name, with the values it is called with.
fn members_rule(
    name: Symbol,
    values: Option<(Vec<ast::Expr>, Vec<ast::ConfigArg>)>,
    at: ast::Span,
) -> ast::Spanned<ast::Pattern> {
    let pattern = match values {
        Some((args, config)) => ast::Pattern::Call {
            name,
            generics: Vec::new(),
            args,
            config,
        },
        None => ast::Pattern::Ref {
            name,
            generics: Vec::new(),
            args: Vec::new(),
            config: Vec::new(),
        },
    };
    ast::Spanned::new(pattern, at)
}

/// **A parsed program together with the interner that produced its
/// identifiers**: a Nikaia record (`parsed.nika`, #4182, ADR-294 D23), built
/// here and read under its old path. The methods below parse into it or build
/// a copy of it; its plain readers are Nikaia's.
pub use crate::Parsed;

impl Parsed {
    /// One hole of a template, parsed into this file's interner
    /// ([`parse_expression`]), once per text **at one site**
    /// (`Parsed.holes`): `site` is the id of the literal the hole is in
    /// ([`crate::ast::id_of`]), so two templates that write the same hole have
    /// nodes of their own, and every reader of one template reads the same
    /// ones ([ADR-340](../../../docs/specification/adr/adr-340.md) D1, D2).
    pub fn parsed_hole(&self, site: u32, text: &str) -> Result<ast::Expr> {
        let key = (site, text.to_text());
        if let Some(expr) = self.holes.access(|holes| holes.get(&key).cloned()) {
            return Ok(expr);
        }
        // **The ids' lock first, then the cache asked again**: two readers of
        // one hole must get the same ids, and the one that parses second would
        // otherwise parse it with numbers of its own. The ids are a copy, so
        // their door builds nothing in their block (ADR-327 D9): the tree
        // leaves it.
        let mut parsed = None;
        self.next_id.update_copied(|next| {
            if let Some(expr) = self.holes.access(|holes| holes.get(&key).cloned()) {
                parsed = Some(Ok(expr));
                return;
            }
            parsed = Some(parse_expression_from(&self.interner, text, *next).map(
                |(expr, after)| {
                    *next = after;
                    self.holes.update(|holes| {
                        holes.insert(key.clone(), expr.clone());
                    });
                    expr
                },
            ));
        });
        parsed.expect("the ids' door runs its block")
    }

    /// **An expression read into this file's tree**, with words of its
    /// interner and ids after its own: a type's rule another file of the
    /// package states, read again where a literal of the type is checked
    /// (ADR-369 D2).
    pub fn read_expression(&self, text: &str) -> Result<ast::Expr> {
        let mut parsed = None;
        self.next_id.update_copied(|next| {
            parsed = Some(parse_expression_from(&self.interner, text, *next).map(
                |(expr, after)| {
                    *next = after;
                    expr
                },
            ));
        });
        parsed.expect("the ids' door runs its block")
    }

    /// **The call a named function stands for where a function value is
    /// kept**: `double` put in a field is `fn(__nikaia_arg0) {
    /// double(__nikaia_arg0) }`, and a method named by its path, `P::add`, is
    /// `fn(__nikaia_arg0, __nikaia_arg1) { __nikaia_arg0.add(__nikaia_arg1) }`
    /// where it takes a `self` (`receiver`), and the call by its path where it
    /// does not. `func` is the name or the path as written. Built once for a
    /// name and an arity, with ids of its own, and read by the checker, which
    /// types it, and the emitter, which writes it - so the two agree about
    /// every key the call is looked up by ([`Parsed::kept_function_text`]).
    pub fn kept_function_call(
        &self,
        func: &ast::Expr,
        arity: i64,
        receiver: bool,
    ) -> (Vec<Symbol>, ast::Expr) {
        assert!(
            matches!(func, ast::Expr::Path(..) | ast::Expr::Variable(..)),
            "a kept function is a name or a path, not {func:?}"
        );
        let key = (self.kept_function_text(func), arity);
        // Built in the cache's block, which keeps it; the copy handed out is
        // taken by reading, outside the block (ADR-327 D9).
        self.kept_calls.update(|built| {
            built.entry(key.clone()).or_insert_with(|| {
                nikaia_compiler::check_walked::check_walked_kept_call(
                    func,
                    arity,
                    receiver,
                    &mut |text| self.interner.intern_string(text),
                )
            });
        });
        self.kept_calls
            .access(|built| built.get(&key).cloned())
            .expect("the kept call was built under the lock")
    }

    /// The same file with only the items `keep` says yes to.
    ///
    /// **The interner travels with them**, which is the whole reason this is a
    /// method rather than a struct literal somewhere: a `Symbol` is meaningful
    /// only with the context it was interned into, so a subset of the items has
    /// to keep the same one. Written for the sub-project a grammar run compiles
    /// ([`crate::grammar_run`]), which wants the types and the grammar and not
    /// the program's `fn main`.
    ///
    /// **The `test` blocks a build set aside do not travel**: such a program is
    /// a build-time run's, which compiles none (ADR-269 D1), and each run
    /// proved every test of the project again (#6138).
    pub fn keeping(&self, keep: impl Fn(&ast::Item) -> bool) -> Parsed {
        // The choosing is `tools/parsed_tree.nika`'s.
        let mut kept = self.with_items(nikaia_compiler::parsed_tree::parsed_kept_items(
            &self.program.items,
            &mut &keep,
        ));
        kept.program.set_aside.clear();
        kept
    }

    /// The same file with `items` in place of its own: the interner, the
    /// dictionaries and the spans travel with them, the caches start empty.
    fn with_items(&self, items: Vec<ast::Spanned<ast::Item>>) -> Parsed {
        Parsed {
            program: ast::Program {
                items,
                set_aside: self.program.set_aside.clone(),
                bare_ranges: self.program.bare_ranges.clone(),
            },
            interner: self.interner.clone(),
            aliases: self.aliases.clone(),
            text_tiers: self.text_tiers.clone(),
            text_views: self.text_views.clone(),
            package: self.package.clone(),
            package_root: self.package_root.clone(),
            hole_wraps: self.hole_wraps.clone(),
            viewed_arms: self.viewed_arms.clone(),
            given_pushes: self.given_pushes.clone(),
            grown_lets: self.grown_lets.clone(),
            dropped_views: self.dropped_views.clone(),
            refused_moves: self.refused_moves.clone(),
            holes: Default::default(),
            kept_calls: Default::default(),
            bounds_beside: nikaia_std::lock::Once::new(),
            bounds: crate::BoundsHeld::none(),
            next_id: nikaia_std::lock::Crossing::new(self.next_id.get()),
            expr_spans: self.expr_spans.clone(),
            weights: self.weights.clone(),
            origin: self.origin.clone(),
            spreads: self.spreads.clone(),
            spread_left: self.spread_left,
            comments: self.comments.clone(),
            dumped_source: None,
            typed_rules: self.typed_rules.clone(),
            copied_from: self.copied_from.clone(),
        }
    }

    /// **Every `&[T]` written back as the `Vec[T]` it is a view of**, for the
    /// sub-program only ([ADR-179](../../../docs/specification/adr/adr-179.md) D3).
    ///
    /// A `&[T]` is the **crossed** form: it is what the program holds once the
    /// build has handed it over. The build itself does not hold one — a parser
    /// produces a `Vec`, and a rule action writing `Section { name, settings }`
    /// with `settings: Vec<Setting>` cannot build a struct whose field is a view
    /// of a run nobody owns.
    ///
    /// So the two programs declare the same struct differently, and that is the
    /// crossing rather than a disagreement: the sub-program is the **growable**
    /// side of [ADR-311](../../../docs/specification/adr/adr-311.md) D1 and the
    /// program is the fixed one. What holds them together is that the **dump** is
    /// generated from the program's declaration and reads a run either way — so a
    /// field the sub-program owns arrives as the list the program views.
    ///
    /// Fields and variant payloads, which is where a type may stand inside a value
    /// this crosses. A parameter or a result is untouched: nothing in the
    /// sub-program calls the program's functions.
    pub fn growing(&self) -> Parsed {
        // The rewriting of the types is `tools/parsed_tree.nika`'s.
        let vec = self.interner.intern_string("Vec");
        self.with_items(nikaia_compiler::parsed_tree::grown_items(
            &self.program.items,
            vec,
        ))
    }
}

/// Parse one expression, interning into an existing table.
///
/// The holes of an interpolated string (`"{a}={s.mean()}"`) are Nikaia
/// expressions inside a literal: they are not seen by the grammar that read the
/// literal, so they are parsed here, with the program's own interner so that
/// the symbols they produce mean the same as everywhere else.
///
/// **Its ids count from 0**, which is for a caller that reads a name out of the
/// result and keeps no tree; a tree that joins a file's takes
/// [`parse_expression_from`].
pub fn parse_expression(interner: &InternerContext, input: &str) -> Result<ast::Expr> {
    Ok(parse_expression_from(interner, input, 0)?.0)
}

/// [`parse_expression`] with the ids counted from `first`, and the next number
/// that is free afterwards: how a hole takes its place among the nodes of the
/// file it is in ([ADR-340](../../../docs/specification/adr/adr-340.md) D1).
pub fn parse_expression_from(
    interner: &InternerContext,
    input: &str,
    first: u32,
) -> Result<(ast::Expr, u32)> {
    fits(input.len())?;
    let context = ParseContext::<Trivia> {
        interner: interner.clone(),
        ..Default::default()
    };

    let mut stream = ParseInput::<Trivia> {
        state: context,
        input: LocatingSlice::new(input),
    };

    let expr = CompilerGrammar::parse_expr()
        .parse_next(&mut stream)
        // A hole has no line of its own to show, so its way out is said beside
        // the headline, where the lowering's message about the hole carries it.
        .map_err(|e| {
            let finding = nikaia_compiler::parse_findings::parse_findings_parse_error(
                &failure_of(&e, input),
                input,
                &mut stops_at_char,
            );
            let said = std::iter::once(&finding.message)
                .chain(&finding.help)
                .map(|part| crate::diagnostics::said(part))
                .collect::<Vec<_>>()
                .join(" ");
            crate::diagnostics::refuse(said)
        })?;

    if !stream.input.is_empty() {
        return Err(crate::diagnostics::refuse(format!(
            "`{}` isn't part of the expression.",
            &input[input.len() - stream.input.len()..]
        )));
    }

    // ADR-383 D2: the hole's nodes take their numbers from `first`, under the
    // lock the caller holds; its spans are its own text's, so none is kept.
    let numbered = nikaia_compiler::node_numbers::node_numbers_expr(expr, first);
    Ok((numbered.expr, numbered.next))
}

/// **A source every `Span` can point into**, or refused before it is read
/// ([ADR-294](../../../docs/specification/adr/adr-294.md) D7).
///
/// A span holds its byte offsets as `u32`, so a file longer than 4 GiB would
/// have nodes whose place cannot be said. None has been written by hand; one
/// that is generated can be split by what generated it.
pub fn fits(length: usize) -> Result<()> {
    let at_most = |n: usize| i64::try_from(n).unwrap_or(i64::MAX);
    match nikaia_compiler::parse_findings::parse_findings_too_long(
        at_most(length),
        at_most(ast::LONGEST_SOURCE),
    ) {
        Some(reason) => Err(crate::diagnostics::refuse(reason)),
        None => Ok(()),
    }
}

/// Where a parse of `input` stops, or `None` where it goes through.
/// **The options of a form that starts one task**, as `async_task_option`
/// reads them (ADR-async-v7 D15, D16, D18): `[within, admission]`, a later
/// one of the same name winning.
/// **The arms of `async(race) { … }`** (ADR-async-v7 D44): each statement of
/// the block is one task, raced as a `select` arm with no binding and an
/// empty body. An expression statement races its expression; any other
/// statement (`x = fetch()`) races a block holding it, which gives nothing.
fn race_arms(block: ast::Block) -> Vec<ast::SelectArm> {
    block
        .stmts
        .into_iter()
        .map(|stmt| {
            let at = stmt.span.start;
            let end = stmt.span.end;
            let value = match stmt.node {
                ast::Stmt::Expr(e) => e,
                other => ast::Expr::Block(
                    ast::Block {
                        stmts: vec![ast::Spanned {
                            node: other,
                            ..stmt
                        }],
                    },
                    ast::NodeId::parsed(),
                ),
            };
            ast::SelectArm {
                binding: None,
                value,
                body: ast::Block { stmts: Vec::new() },
                at,
                end,
            }
        })
        .collect()
}

fn async_task_options(
    head: Vec<(usize, ast::Expr)>,
    tail: Vec<(usize, ast::Expr)>,
) -> [Option<ast::Expr>; 2] {
    let mut options: [Option<ast::Expr>; 2] = [None, None];
    for (which, value) in head.into_iter().chain(tail) {
        options[which] = Some(value);
    }
    options
}

/// The options of `async e` (`async_one_option`): `within:`, `admission:`
/// and `on:` (ADR-steps-v1 D1), a later one of the same name winning.
fn async_one_options(
    head: Vec<(usize, ast::Expr)>,
    tail: Vec<(usize, ast::Expr)>,
) -> [Option<ast::Expr>; 3] {
    let mut options: [Option<ast::Expr>; 3] = [None, None, None];
    for (which, value) in head.into_iter().chain(tail) {
        options[which] = Some(value);
    }
    options
}

fn stops_at(input: &str) -> Option<usize> {
    let mut stream = ParseInput::<Trivia> {
        state: ParseContext::<Trivia>::default(),
        input: LocatingSlice::new(input),
    };
    match CompilerGrammar::parse_program().parse_next(&mut stream) {
        Ok(_) if stream.input.is_empty() => None,
        Ok(_) => Some(input.len() - stream.input.len()),
        Err(e) => Some(e.offset),
    }
}

/// The character index a byte offset of `source` stands at - what the parse
/// errors in Nikaia (`tools/parse_errors.nika`) count in.
fn char_of(source: &str, byte: usize) -> i64 {
    nikaia_compiler::parse_findings::parse_findings_char_of(source, byte as i64)
}

/// Where a parse of `input` stops, as a character index, or -1 where it goes
/// through: what the readings in Nikaia ask of a program changed to see
/// whether it would have got further.
fn stops_at_char(input: &str) -> i64 {
    stops_at(input).map_or(-1, |byte| char_of(input, byte))
}

/// What the generated parser reported, for the parse errors in Nikaia.
fn failure_of(error: &ParseError, source: &str) -> nikaia_compiler::parse_errors::Failure {
    nikaia_compiler::parse_errors::Failure {
        offset: char_of(source, error.offset),
        expected: error.expected.iter().map(String::from).collect(),
        also: error.also.iter().map(String::from).collect(),
        has_found: error.found.is_some(),
        found: error.found.as_ref().map(String::from).unwrap_or_default(),
        has_message: error.message.is_some(),
        message: error.message.as_ref().map(String::from).unwrap_or_default(),
    }
}

/// The refusal of a text the grammar below went through, or did not
/// (`left` bytes stand after what it read), from what it noted on the way.
fn refused_after(
    seen: &Trivia,
    input: &str,
    left: usize,
) -> Option<nikaia_compiler::findings::Finding> {
    use nikaia_compiler::parse_findings as refusals;
    // **`mut` in front of one name of a lambda's tuple pattern** (`NK1307`,
    // ADR-views-v5 D24); a `let`'s and a `for`'s take it (section 6, #1133).
    if let Some(at) = seen.mut_name {
        return Some(refusals::parse_findings_mut_name_in_a_tuple(at as i64));
    }
    // **`async` before a `let`, a loop or a function's declaration**
    // (`NK2115`, ADR-async-v7 D5).
    if let Some((at, word)) = seen.misplaced_async {
        return Some(refusals::parse_findings_misplaced_async(at as i64, word));
    }
    // **`limit:` on a form that starts one task** (`NK2112`, ADR-async-v7 D15).
    if let Some(at) = seen.one_task_limit {
        return Some(refusals::parse_findings_one_task_limit(at as i64));
    }
    // The generated entry point already refuses leftover input; this is a
    // backstop so a partial parse can never be reported as a success.
    (left > 0).then(|| {
        refusals::parse_findings_at(
            (input.len() - left) as i64,
            String::new(),
            "The parser stopped here, before the end of the file.".to_text(),
            Vec::new(),
            None,
        )
    })
}

/// The refusal of a parse that failed. **An unclosed `/* … */` is reported at
/// its opening** and not at the end of the file, which is the one place a
/// parse error's position is the reader's to be told rather than the parser's
/// ([ADR-307](../../../../docs/specification/adr/adr-307.md) D2).
fn refused_at(error: &ParseError, input: &str) -> nikaia_compiler::findings::Finding {
    nikaia_compiler::parse_findings::parse_findings_failure(
        &failure_of(error, input),
        input,
        &mut stops_at_char,
    )
}

/// The comments a parse ran over, in order.
fn comments_seen(seen: &Trivia) -> Vec<ast::Span> {
    let spans = seen.core.starts.iter().zip(&seen.core.ends);
    spans
        .map(|(&start, &end)| ast::Span::from(start as usize..end as usize))
        .collect()
}

/// What the grammar below makes of a text, before any pass and with its words
/// in `interner`: the tree and its comments, or the refusal; what
/// `parser_compare.nika` holds the Nikaia grammar equal to (#4032, #4783). It
/// goes with this grammar (#557).
pub fn tree_before_the_passes(
    input: &str,
    interner: &InternerContext,
) -> nikaia_compiler::parser_compare::ParserCompareRust {
    let mut stream = ParseInput::<Trivia> {
        state: ParseContext::<Trivia> {
            interner: interner.clone(),
            ..Default::default()
        },
        input: LocatingSlice::new(input),
    };
    let read = CompilerGrammar::parse_program().parse_next(&mut stream);
    let seen = &stream.state.user_state;
    let refusal = match &read {
        Ok(_) => refused_after(seen, input, stream.input.len()),
        Err(error) => Some(refused_at(error, input)),
    };
    nikaia_compiler::parser_compare::ParserCompareRust {
        comments: comments_seen(seen),
        program: read.ok().filter(|_| refusal.is_none()),
        refusal,
    }
}

pub fn parse_to_ast(input: &str) -> Result<Parsed> {
    let mut parsed = parse_unrefined(input)?;
    complete_package(&mut [&mut parsed]).map_err(|(_, error)| error)?;
    // **What a `String` field or result is below is decided here, once**
    // ([ADR-text-representation-v2](../../../../docs/specification/adr/adr-text-representation-v2.md)): by what flows
    // into it, and written into its type so every later reader agrees.
    crate::text_tiers::refine(&mut parsed);
    Ok(parsed)
}

/// **A file of a package as it was written, its text tiers not decided yet**:
/// the package's loader completes the files (`complete_package`) and decides
/// the tiers once every file is parsed, reading the published
/// fields of the others (`text_tiers::refine_package`,
/// [ADR-text-representation-v2](../../../../docs/specification/adr/adr-text-representation-v2.md) D17, #956).
pub fn parse_unrefined(input: &str) -> Result<Parsed> {
    parse_spread(input, &Spreads::new())
}

/// How wide the spreads of a file's calls are, by the byte each stands at
/// (`CheckFacts::spreads`).
pub type Spreads = std::collections::BTreeMap<i64, nikaia_compiler::spread::SpreadWidth>;

/// [`parse_unrefined`], each call with a spread in `spreads` written out
/// (ADR-call-spread-v1 D1, `spread.nika`).
pub fn parse_spread(input: &str, spreads: &Spreads) -> Result<Parsed> {
    fits(input.len())?;
    // Generated parsers run on a `Stateful` stream: `LocatingSlice` supplies the
    // spans, `ParseContext` carries the shared parser state including the
    // interner. Cloning the interner out shares it (it is an `Arc` inside), so
    // the handles in the AST stay resolvable after parsing.
    let context = ParseContext::<Trivia>::default();
    let interner = context.interner.clone();

    let mut stream = ParseInput::<Trivia> {
        state: context,
        input: LocatingSlice::new(input),
    };

    // `parse_<rule>()` is a factory: calling it builds the parser, which we then
    // drive with `.parse_next()`.
    let program = CompilerGrammar::parse_program()
        .parse_next(&mut stream)
        // A refusal and not a failure of this compiler: the program is what is
        // wrong, so it leaves without a backtrace (`diagnostics::Refused`).
        .map_err(|e| refuse_parsing(refused_at(&e, input), input))?;
    if let Some(finding) = refused_after(&stream.state.user_state, input, stream.input.len()) {
        return Err(refuse_parsing(finding, input));
    }

    // ADR-383 D2: the numbering pass, right after the grammar and before
    // the first rewrite; the spans the rules put on the ids move into the
    // table, by number (D4).
    // ADR-370 D3: the weights of conditions come off the tree there.
    let weight_words = vec![
        interner.intern_string("@likely"),
        interner.intern_string("@unlikely"),
    ];
    let self_word = interner.intern_string("Self");
    let plan = nikaia_compiler::spread::spread_plan(
        &mut |text| interner.intern_string(text),
        spreads.clone(),
    );
    let numbered = nikaia_compiler::node_numbers::node_numbers_items(
        input,
        program.items,
        0,
        weight_words,
        Some(self_word),
        Some(plan),
    );
    let weights = numbered.weights.into_iter().collect();
    let spreads = numbered.spreads.into_iter().collect();
    let program = ast::Program {
        items: numbered.items,
        set_aside: program.set_aside,
        bare_ranges: numbered.bare_ranges,
    };
    let after_ids = numbered.next;
    let expr_spans = numbered
        .spans
        .into_iter()
        .enumerate()
        .filter_map(|(at, span)| Some((at as u32, span?)))
        .collect();
    let comments = comments_seen(&stream.state.user_state);
    let aliases = nikaia_compiler::parsed_tree::aliases_of(&program.items, &interner);
    Ok(Parsed {
        program,
        interner,
        aliases,
        text_tiers: Vec::new(),
        text_views: std::collections::BTreeSet::new(),
        package: None,
        package_root: None,
        hole_wraps: std::collections::BTreeMap::new(),
        viewed_arms: std::collections::BTreeSet::new(),
        given_pushes: std::collections::BTreeSet::new(),
        grown_lets: std::collections::BTreeSet::new(),
        dropped_views: std::collections::BTreeSet::new(),
        refused_moves: std::collections::BTreeMap::new(),
        holes: Default::default(),
        kept_calls: Default::default(),
        bounds_beside: nikaia_std::lock::Once::new(),
        bounds: crate::BoundsHeld::none(),
        next_id: nikaia_std::lock::Crossing::new(after_ids),
        expr_spans,
        weights,
        origin: nikaia_compiler::source_place::source_nowhere(),
        spreads,
        spread_left: numbered.spread_left,
        comments,
        dumped_source: crate::check::accepted_dump_dir().map(|_| input.to_text()),
        typed_rules: None,
        copied_from: None,
    })
}

/// **What a package's files say to each other about grammar rules that take
/// types** (`GrammarTypesPackage`, `grammar_types.nika`), with the words its
/// types are spelled in.
pub struct TypedRules {
    package: nikaia_compiler::grammar_types::GrammarTypesPackage,
    words: InternerContext,
}

impl std::fmt::Debug for TypedRules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TypedRules")
    }
}

/// **The rewrites that wait for every file of a package**, in place, before
/// any reader sees the trees; a refusal comes with the place of its file.
///
/// **A rule may take types** ([ADR-grammar-typed-read-v2](../../../../docs/specification/adr/adr-grammar-typed-read-v2.md)
/// D1, Part II 10.8): each call `G::read[i64](input)` of an entry that takes
/// types becomes the call of its copy, `G::read__i64(input)`, in whichever
/// file it stands, and the file that declares `G` holds one copy of the rules
/// per list of type arguments (`grammar_types.nika`, #3583), so no later
/// reader sees a rule that takes types.
///
/// **A rule of another package is copied where it is called**
/// (ADR-specialization-1 D9): `toml::Toml::read[File](text)` names a type only
/// the calling package knows, so the grammar's item is taken from the
/// library's file, its names written by the library's path
/// (`grammar_packages.nika`), and copied as one the caller declares. Each such
/// file is handed back ([`CopiedFile`]). So is a function that hands its type
/// to such a rule (`grammar_types_functions`), and one that walks a type's
/// shape (`walks_taken`, #4619, #5012).
pub fn complete_packages(
    packages: &mut [PackageFiles<'_>],
) -> std::result::Result<Vec<CopiedFile>, ((usize, usize), anyhow::Error)> {
    use nikaia_compiler::grammar_types as types;
    let words = InternerContext::default();
    let mut read: Vec<types::GrammarTypesPackage> = packages
        .iter()
        .map(|package| {
            let mut said = types::grammar_types_package();
            for file in &package.files {
                types::grammar_types_read(
                    &file.program.items,
                    &file.interner,
                    &file.aliases,
                    &mut |text| words.intern_string(text),
                    &mut said,
                );
            }
            said
        })
        .collect();
    if packages.len() > 1 {
        walks_taken(packages, &mut read);
    }
    let mut copied = Vec::new();
    if read.iter().any(types::grammar_types_needed) {
        let read = with_forwards(read, packages, &words);
        let mut known = Vec::new();
        for (at, package) in packages.iter_mut().enumerate() {
            let mut said = read[at].clone();
            beside(&mut said, &read, package, false, &words);
            for (file, parsed) in package.files.iter_mut().enumerate() {
                call_copies(parsed, file, &words, &mut said)
                    .map_err(|error| ((at, file), error))?;
            }
            // What only the copies it takes name (#5085).
            beside(&mut said, &read, package, true, &words);
            known.push(said);
        }
        // The library's files as they were written, before their own copies.
        // A function's copy asks for more, of its own package's or another's
        // rules, so both are taken until nothing more is asked for.
        let mut typed_rules = Vec::new();
        for (at, mut said) in known.into_iter().enumerate() {
            let mut files;
            loop {
                let asked = said.asked.len();
                for file in 0..packages[at].files.len() {
                    let parsed = &mut *packages[at].files[file];
                    if let Some(refusal) = function_copies(parsed, "", &words, &mut said) {
                        let (said_in, error) = placed(refusal, &said, &packages[at].files);
                        return Err(((at, said_in.unwrap_or(file)), error));
                    }
                }
                files = Vec::new();
                for (from, theirs) in taken_by(packages, at, &said, &read)? {
                    let called = packages[at].called[from].clone().unwrap_or_default();
                    for (file, mut parsed) in theirs {
                        if let Some(refusal) =
                            function_copies(&mut parsed, &called, &words, &mut said)
                        {
                            return Err(match placed(refusal, &said, &packages[at].files) {
                                (Some(said_in), error) => ((at, said_in), error),
                                (None, error) => ((from, file), error),
                            });
                        }
                        files.push((from, file, parsed));
                    }
                }
                if said.asked.len() == asked {
                    break;
                }
            }
            let typed = std::sync::Arc::new(TypedRules {
                package: said,
                words: words.clone(),
            });
            for (from, file, mut parsed) in files {
                if let Some(refusal) = make_copies(&mut parsed, &typed) {
                    return Err(match placed(refusal, &typed.package, &packages[at].files) {
                        (Some(said_in), error) => ((at, said_in), error),
                        (None, error) => ((from, file), error),
                    });
                }
                parsed.typed_rules = Some(typed.clone());
                copied.push(CopiedFile {
                    package: at,
                    from: (from, file),
                    parsed,
                });
            }
            typed_rules.push(typed);
        }
        for (at, typed) in typed_rules.iter().enumerate() {
            for file in 0..packages[at].files.len() {
                if let Some(refusal) = make_copies(packages[at].files[file], typed) {
                    let (said_in, error) = placed(refusal, &typed.package, &packages[at].files);
                    return Err(((at, said_in.unwrap_or(file)), error));
                }
                packages[at].files[file].typed_rules = Some(typed.clone());
            }
        }
    }
    for (at, package) in packages.iter_mut().enumerate() {
        for (file, parsed) in package.files.iter_mut().enumerate() {
            written_out(parsed).map_err(|error| ((at, file), error))?;
        }
    }
    Ok(copied)
}

/// **What the packages of a build say, with the functions that hand a type of
/// their own to a rule that takes types** (ADR-grammar-typed-read-v2 D10):
/// one may hand it to another's, in any package, so each is asked until none
/// is met (`grammar_types_forwards`).
fn with_forwards(
    mut read: Vec<nikaia_compiler::grammar_types::GrammarTypesPackage>,
    packages: &[PackageFiles<'_>],
    words: &InternerContext,
) -> Vec<nikaia_compiler::grammar_types::GrammarTypesPackage> {
    use nikaia_compiler::grammar_types as types;
    let mut said: Vec<_> = (0..packages.len())
        .map(|at| {
            let mut said = read[at].clone();
            beside(&mut said, &read, &packages[at], false, words);
            said
        })
        .collect();
    let mut met = true;
    while met {
        met = false;
        for (at, package) in packages.iter().enumerate() {
            for file in &package.files {
                let interner = &file.interner;
                met |= types::grammar_types_forwards(
                    &file.program.items,
                    interner,
                    &file.aliases,
                    &mut |text| interner.intern_string(text),
                    &mut said[at],
                );
            }
        }
        for (from, own) in read.iter_mut().enumerate() {
            own.forwards = said[from].forwards.clone();
            own.forwards.retain(|(of, _), _| of.is_empty());
            own.made = said[from].made.clone();
            for (at, package) in packages.iter().enumerate() {
                if let Some(called) = package.called[from]
                    .as_ref()
                    .filter(|_| !package.unnamed[from])
                {
                    met |= types::grammar_types_forwards_beside(
                        &mut said[at],
                        own,
                        called,
                        package.tests[from],
                    );
                }
            }
        }
    }
    read
}

/// What a package `said`, with what each other says it may call
/// (`grammar_types_beside`), by the names it calls them: those its own files
/// name, or those `unnamed` there (#5085).
fn beside(
    said: &mut nikaia_compiler::grammar_types::GrammarTypesPackage,
    read: &[nikaia_compiler::grammar_types::GrammarTypesPackage],
    package: &PackageFiles<'_>,
    unnamed: bool,
    words: &InternerContext,
) {
    for (from, theirs) in read.iter().enumerate() {
        if let Some(called) = package.called[from]
            .as_ref()
            .filter(|_| package.unnamed[from] == unnamed)
        {
            nikaia_compiler::grammar_types::grammar_types_beside(
                said,
                theirs,
                called,
                package.tests[from],
                words,
                &mut |text| words.intern_string(text),
            );
        }
    }
}

/// One package of a build: its files, and what it calls each package of the
/// build, by its place, `None` for itself and for the program; `unnamed` marks
/// each that its own files do not name, only a copy it takes (#5085), and
/// `tests` each whose own test program it is (ADR-403 D1).
pub struct PackageFiles<'a> {
    pub files: Vec<&'a mut Parsed>,
    pub called: Vec<Option<String>>,
    pub unnamed: Vec<bool>,
    pub tests: Vec<bool>,
}

/// **The grammars of a library's file as the package that calls them has
/// them**: a file of `package`, whose text is that of the library's `from`.
pub struct CopiedFile {
    pub package: usize,
    pub from: (usize, usize),
    pub parsed: Parsed,
}

/// **The calls of functions that exist only as copies, each made the call of
/// the calling package's own** (ADR-specialization-1 D9, #5012), until no
/// package calls one more: a function that hands its type parameter to
/// another package's shape walk is one itself.
fn walks_taken(
    packages: &mut [PackageFiles<'_>],
    read: &mut [nikaia_compiler::grammar_types::GrammarTypesPackage],
) {
    use nikaia_compiler::grammar_types as types;
    loop {
        for (package, said) in packages.iter().zip(read.iter_mut()) {
            let views: Vec<_> = package.files.iter().map(|file| file.view()).collect();
            let walked =
                nikaia_compiler::check_program::check_program_walks(&views, &said.shapes_beside);
            types::grammar_types_walked(said, walked);
        }
        let theirs = read.to_vec();
        let mut met = false;
        for (package, said) in packages.iter_mut().zip(read.iter_mut()) {
            for (from, theirs) in theirs.iter().enumerate() {
                if let Some(called) = package.called[from]
                    .as_ref()
                    .filter(|_| !package.unnamed[from])
                {
                    types::grammar_types_copied_beside(said, theirs, called, package.tests[from]);
                }
            }
            for file in &mut package.files {
                met |= take_walks(file, said);
            }
        }
        if !met {
            return;
        }
    }
}

/// The calls one file makes of functions that exist only as copies, each made
/// the call of the package's own; whether it made one.
fn take_walks(
    file: &mut Parsed,
    package: &mut nikaia_compiler::grammar_types::GrammarTypesPackage,
) -> bool {
    let interner = file.interner.clone();
    nikaia_compiler::grammar_types::grammar_types_take(
        &mut file.program.items,
        &interner,
        &file.aliases,
        &mut |text| interner.intern_string(text),
        package,
    )
}

/// Whether the package of `files` has something that is copied where another
/// package calls it.
pub fn offers_typed_rules(files: &[Parsed]) -> bool {
    use nikaia_compiler::grammar_types as types;
    let words = InternerContext::default();
    let mut said = types::grammar_types_package();
    for parsed in files {
        types::grammar_types_read(
            &parsed.program.items,
            &parsed.interner,
            &parsed.aliases,
            &mut |text| words.intern_string(text),
            &mut said,
        );
    }
    // The packages it calls are not read here, so each may be a walk.
    let views: Vec<_> = files.iter().map(Parsed::view).collect();
    let beside = types::grammar_types_paths_called(&views);
    let walked = nikaia_compiler::check_program::check_program_walks(&views, &beside);
    types::grammar_types_walked(&mut said, walked);
    types::grammar_types_copied_elsewhere(&said)
}

/// [`complete_packages`] of one package alone.
pub fn complete_package(
    files: &mut [&mut Parsed],
) -> std::result::Result<(), (usize, anyhow::Error)> {
    let files = files.iter_mut().map(|file| &mut **file).collect();
    let package = PackageFiles {
        files,
        called: vec![None],
        unnamed: vec![false],
        tests: vec![false],
    };
    complete_packages(&mut [package])
        .map(|_| ())
        .map_err(|((_, file), error)| (file, error))
}

/// The files of one package that declare what another takes of it, by their
/// places.
type TakenFiles = Vec<(usize, Parsed)>;

/// **What the package at `at` takes of each other one**: what its files call,
/// and what the functions it takes call of a third package.
fn taken_by(
    packages: &[PackageFiles<'_>],
    at: usize,
    package: &nikaia_compiler::grammar_types::GrammarTypesPackage,
    read: &[nikaia_compiler::grammar_types::GrammarTypesPackage],
) -> std::result::Result<Vec<(usize, TakenFiles)>, ((usize, usize), anyhow::Error)> {
    use nikaia_compiler::grammar_types as types;
    let called = &packages[at].called;
    let mut wanted: Vec<std::collections::BTreeSet<String>> = called
        .iter()
        .map(|called| match called {
            Some(called) => types::grammar_types_asked_of_package(package, called),
            None => Default::default(),
        })
        .collect();
    loop {
        let before = wanted.clone();
        let mut out = Vec::new();
        for from in 0..packages.len() {
            let Some(word) = called[from].as_ref().filter(|_| !wanted[from].is_empty()) else {
                continue;
            };
            let mut on = std::collections::BTreeMap::new();
            let mut thirds = std::collections::BTreeMap::new();
            for (there, here) in packages[from].called.iter().zip(called) {
                if let (Some(there), Some(here)) = (there, here) {
                    types::grammar_types_handed_on(&read[from], there, here, &mut on);
                    thirds.insert(there.clone(), here.clone());
                }
            }
            let asked = std::mem::take(&mut wanted[from]);
            let (files, met) = taken(
                &packages[from].files,
                asked,
                word,
                &read[from],
                &on,
                &thirds,
            )
            .map_err(|(file, error)| ((from, file), error))?;
            for named in met {
                match named.split_once("::") {
                    Some((third, named)) => {
                        let third = called
                            .iter()
                            .position(|word| word.as_deref() == Some(third));
                        if let Some(third) = third {
                            wanted[third].insert(named.to_text());
                        }
                    }
                    None => {
                        wanted[from].insert(named);
                    }
                }
            }
            out.push((from, files));
        }
        // What was met of a package already read: once more, with it.
        if wanted == before {
            return Ok(out);
        }
    }
}

/// The grammars and functions `wanted` of a library's `files` and what they
/// need copied with them (`grammar_packages_taken`), for a package that calls
/// the library `called`: each file that declares some of it, by its place,
/// and every name met, one of a third package (`on`) by its path. `thirds` is
/// what the package calls each third one, by the library's word for it.
fn taken(
    files: &[&mut Parsed],
    mut wanted: std::collections::BTreeSet<String>,
    called: &str,
    library: &nikaia_compiler::grammar_types::GrammarTypesPackage,
    on: &std::collections::BTreeMap<String, String>,
    thirds: &std::collections::BTreeMap<String, String>,
) -> std::result::Result<(TakenFiles, std::collections::BTreeSet<String>), (usize, anyhow::Error)> {
    // Written out beside the library's own types, which the copy's file has not.
    let mut whole = Vec::new();
    for (at, theirs) in files.iter().enumerate() {
        let mut file = theirs.with_items(theirs.program.items.clone());
        written_out(&mut file).map_err(|error| (at, error))?;
        whole.push(file);
    }
    loop {
        let mut read = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        for (at, file) in whole.iter().enumerate() {
            let interner = file.interner.clone();
            let items = nikaia_compiler::grammar_packages::grammar_packages_taken(
                &file.program.items,
                &wanted,
                called,
                &library.declared,
                &library.made,
                on,
                thirds,
                &interner,
                &mut |text| interner.intern_string(text),
                &mut read,
            );
            if items
                .iter()
                .any(|item| !matches!(item.node, ast::Item::Import { .. }))
            {
                let aliases = nikaia_compiler::parsed_tree::aliases_of(&items, &interner);
                let mut copy = file.with_items(items);
                copy.aliases = aliases;
                copy.copied_from = Some(called.to_text());
                out.push((at, copy));
            }
        }
        // What was met and is not taken yet: once more, with it.
        let met = wanted.len();
        wanted.extend(read);
        if wanted.len() == met {
            return Ok((out, wanted));
        }
    }
}

/// A refusal of the copying at the call that asked for the copy: the file of
/// the calling package it stands in, `None` where no call did.
fn placed(
    mut refusal: nikaia_compiler::grammar_types::GrammarTypesRefusal,
    said: &nikaia_compiler::grammar_types::GrammarTypesPackage,
    files: &[&mut Parsed],
) -> (Option<usize>, anyhow::Error) {
    let asked = said.asked.get(refusal.call as usize);
    if let Some(asked) = asked
        && let Some(span) = files[asked.file as usize].expr_spans.get(&asked.id)
    {
        refusal.span = *span;
    }
    (asked.map(|a| a.file as usize), a_types_refusal(refusal))
}

/// **A file parsed again, completed as `was` was**: against the calls and
/// declarations its package was completed with.
pub fn complete_again(again: &mut Parsed, was: &Parsed) -> anyhow::Result<()> {
    if let Some(typed) = &was.typed_rules {
        // Its calls are among the package's already.
        let mut package = nikaia_compiler::grammar_types::grammar_types_package();
        package.rules = typed.package.rules.clone();
        package.entries = typed.package.entries.clone();
        package.forwards = typed.package.forwards.clone();
        package.copied = typed.package.copied.clone();
        take_walks(again, &mut package);
        call_copies(again, 0, &typed.words, &mut package)?;
        let mut package = typed.package.clone();
        if let Some(refusal) = function_copies(again, "", &typed.words, &mut package) {
            return Err(a_types_refusal(refusal));
        }
        if let Some(refusal) = make_copies(again, typed) {
            return Err(a_types_refusal(refusal));
        }
        again.typed_rules = Some(typed.clone());
    }
    written_out(again)
}

/// The calls of rules that take types in one file, each made the call of its
/// copy and asked for in `package`.
fn call_copies(
    file: &mut Parsed,
    at: usize,
    words: &InternerContext,
    package: &mut nikaia_compiler::grammar_types::GrammarTypesPackage,
) -> anyhow::Result<()> {
    let interner = file.interner.clone();
    match nikaia_compiler::grammar_types::grammar_types_call(
        &mut file.program.items,
        at as i64,
        &file.expr_spans,
        &interner,
        &file.aliases,
        &mut |text| interner.intern_string(text),
        &mut |text| words.intern_string(text),
        package,
    ) {
        Some(refusal) => Err(a_types_refusal(refusal)),
        None => Ok(()),
    }
}

/// The copies the package asks for of the functions one file declares that
/// hand their types on (`grammar_types_functions`), `owner` the package the
/// file is taken from; the first that cannot be made.
fn function_copies(
    file: &mut Parsed,
    owner: &str,
    words: &InternerContext,
    package: &mut nikaia_compiler::grammar_types::GrammarTypesPackage,
) -> Option<nikaia_compiler::grammar_types::GrammarTypesRefusal> {
    if !package.asked.iter().any(|asked| asked.function) {
        return None;
    }
    let interner = file.interner.clone();
    let expanded = nikaia_compiler::grammar_types::grammar_types_functions(
        &file.program.items,
        owner,
        words,
        &interner,
        &file.aliases,
        &mut |text| interner.intern_string(text),
        &mut |text| words.intern_string(text),
        package,
    );
    put_copies(file, expanded)
}

/// The copies the package asks for of the rules one file declares, and the
/// first that cannot be made.
fn make_copies(
    file: &mut Parsed,
    typed: &TypedRules,
) -> Option<nikaia_compiler::grammar_types::GrammarTypesRefusal> {
    let interner = file.interner.clone();
    let expanded = nikaia_compiler::grammar_types::grammar_types_copy(
        std::mem::take(&mut file.program.items),
        &typed.package,
        &typed.words,
        &interner,
        &mut |text| interner.intern_string(text),
    );
    put_copies(file, expanded)
}

/// A file's items with the copies put in, and the first refusal.
fn put_copies(
    file: &mut Parsed,
    expanded: nikaia_compiler::grammar_types::GrammarTypesExpanded,
) -> Option<nikaia_compiler::grammar_types::GrammarTypesRefusal> {
    file.program.items = expanded.items;
    // A copy's node, which took an id of its own, stands where the rule's did.
    for (made, was) in expanded.again {
        if let Some(span) = file.expr_spans.get(&was).copied() {
            file.expr_spans.insert(made, span);
        }
    }
    expanded.refused.into_iter().next()
}

/// The rewrites one file needs nothing beside it for.
fn written_out(parsed: &mut Parsed) -> anyhow::Result<()> {
    // ADR-patterns-v1: a one-variant enum written by its type's name becomes the long
    // form here, before any reader sees the tree.
    crate::one_variant::expand(parsed)?;
    // ADR-369: a struct's rules, written out as the `assert`s they mean at
    // each construction, each exit of a method that changes the value, and
    // each entry that reads one.
    crate::type_rules::expand(parsed)
}

impl Parsed {
    /// **The calls this file's grammars are copied for**, in words, and
    /// nothing where it declares none that takes types: what the file lowers
    /// to beside its own text.
    pub fn typed_calls(&self) -> String {
        self.typed_rules.as_ref().map_or_else(String::new, |typed| {
            nikaia_compiler::grammar_types::grammar_types_asked_words(
                &self.program.items,
                &typed.package,
                &typed.words,
                &self.interner,
            )
        })
    }
}

/// A refusal of the copying (`tools/grammar_types.nika`), as the compiler's.
fn a_types_refusal(refusal: nikaia_compiler::grammar_types::GrammarTypesRefusal) -> anyhow::Error {
    refused(nikaia_compiler::parse_findings::parse_findings_types_refusal(refusal))
}

/// The refusal a parse error travels as: the finding for whoever has the path
/// to render it at, and a line with its position for whoever does not
/// (`tools/parse_findings.nika`).
fn refuse_parsing(finding: nikaia_compiler::findings::Finding, source: &str) -> anyhow::Error {
    refused(nikaia_compiler::parse_findings::parse_findings_refusal(
        finding, source,
    ))
}

/// A refusal `tools/parse_findings.nika` made, as the compiler's.
fn refused(refusal: nikaia_compiler::parse_findings::ParseFindingsRefusal) -> anyhow::Error {
    crate::diagnostics::refuse_finding(
        crate::ledger_columns::finding_of(refusal.finding),
        refusal.line,
    )
}

// --- Action-block helpers ---
//
// The generated parser is a module with `use super::*`, so these are in scope
// inside the action blocks below. They exist because a PEG has no precedence
// table: the expression rules parse a head and a list of tails, and the shape
// is rebuilt here.

// --- Grammar Definition ---

grammar! {
    grammar CompilerGrammar {
        collect nikaia_std::block::List;
        use nikaia_std::block::names::{format, vec};
        use crate::ast::*;
        use winnow::ascii::{digit1, multispace1};

        state Trivia;

        // Declared so the validator knows the name; the parsers themselves are
        // above ([ADR-135](../../../../docs/specification/adr/adr-135.md) D3,
        // [ADR-285](../../../../docs/specification/adr/adr-285.md) D16).
        extern rule same_line -> ();
        extern rule new_line -> ();
        extern rule number_lit -> (u64, bool);
        extern rule negative_number_lit -> (u64, bool);
        extern rule float_end -> ();
        extern rule doc_here -> Option<String>;

        // --- Entry Point ---
        // Rule 'program' -> generates 'parse_program'
        pub rule program -> Program =
            items:item*
            -> {
                Program { items, set_aside: Vec::new(), bare_ranges: Vec::new() }
            }

        // Comments are whitespace, and `WS` is the only place that can be said:
        // the generator inserts it between the tokens of every syntactic rule.
        // All three are UPPERCASE on purpose - a lowercase `comment` would be
        // syntactic, so the generator would insert `WS` between *its* tokens,
        // and `WS` calls it. That cycle recurses until the stack is gone.
        //
        // **All three record where they ended**
        // ([ADR-135](../../../../docs/specification/adr/adr-135.md) D3), which
        // is the only way a later rule can find out that a line break stood in
        // front of it: the generator skips trivia before an alternative is
        // tried, so the break is gone by the time anything could look.
        rule WSE = w:multispace1 @ at -> { _state.user().ran(at, w.contains('\n')) }
        rule WS = (WSE | COMMENT | BLOCK_COMMENT)*
        rule COMMENT @= "//" body:until(line_ending) -> { _state.user().comment(_span, body) }

        // **`/* … */`, and it nests**
        // ([ADR-307](../../../../docs/specification/adr/adr-307.md) D1, D2).
        // Whitespace to the parser exactly as a line comment is, which is why
        // it is listed in `WS` and nowhere else: the generator puts `WS`
        // between the tokens of every syntactic rule, so a block comment stands
        // wherever whitespace may - inside an argument list, inside a
        // `grammar { … }` block, across as many lines as it needs.
        //
        // `BLOCK_INNER` tries the nested comment **first**, which is the whole
        // of D2: at a `/*` the recursion takes it, so `/* a /* b */ c */` is one
        // comment ending at the second close. Only where the inner one has no
        // close does the `any` alternative take the slash, which is the case the
        // cut below is about.
        //
        // **The cut is what puts the error at the opening** (D2). Once `/*` has
        // been read this input is a block comment and nothing else, so an
        // unclosed one fails here rather than letting `WS` succeed with zero
        // repetitions and the `/*` reaching the next rule as a token nobody
        // wants. A cut reaches all the way up, which is why the message names
        // this position.
        //
        // **A `/*` inside a string literal is text** (D1), and `STRING` below
        // needs no help to say so: it is a lexical rule, so no implicit `WS`
        // runs between its characters and nothing here is ever asked.
        rule BLOCK_COMMENT # "block comment" @= "/*" => BLOCK_INNER* "*/"
            -> { _state.user().block_comment(_span) }

        // One step inside a block comment: a nested comment, or one character
        // that is not the close. **Tried in that order**, which is the whole of
        // D2 - at a `/*` the recursion takes it, so the first `*/` closes the
        // inner comment and not this one.
        //
        // It hands back a `char` it has no use for, and the reason is the
        // generator: two alternatives of different value types make it write a
        // unit conversion, which `clippy::unused_unit` refuses. The nested arm
        // answers with a space, which is what a comment is to the parser anyway.
        rule BLOCK_INNER -> char =
            BLOCK_COMMENT -> { ' ' }
          | not("*/") c:any -> { c }

        // String literals keep their escapes: the boundary of a frame is
        // written `"\n"`, and what the emitter hands to the parser backend is
        // that same text. The built-in `string` recognizes only `\\` and `\"`,
        // which is one escape short of a newline.
        //
        // UPPERCASE: a lexical rule, or the implicit whitespace would eat the
        // spaces inside the literal.
        rule STRING -> String =
            "\"" parts:STR_CHAR* "\"" -> { parts.into_iter().collect() }

        rule STR_CHAR -> String =
            "\\" c:any -> {
                let mut s = String::from("\\");
                s.push(c);
                s
            }
          | not("\"") c:any -> { c.to_text() }

        // The explicit form, for the leading and trailing positions where there
        // is no preceding token for the implicit `WS` to follow.
        // --- Top-Level Items ---
        //
        // `grammar` and `struct` come before `fn`: all three are keyword-led,
        // and the order is what keeps `grammar` from being read as an
        // identifier.
        // `@=` puts the byte range this rule matched into `_span`, which is how
        // every node below gets the place in the `.nika` file it came from. The
        // range runs on to the next token, over the space and comments between;
        // `cut` ends it at the node's own last token (#5052).
        // Without it a diagnostic can only name generated Rust.
        // Labelled, here and below: where one of these fails at the position
        // it started at, none of its alternatives got anywhere, and listing
        // what each could have begun with says less than the word for what was
        // expected. A rule that got *further* keeps its own message - the
        // label only replaces the list (winnow-grammar `# "…"`).
        // **And every arm takes the prose standing in front of it**
        // ([ADR-307](../../../../docs/specification/adr/adr-307.md) D4). The
        // `///` lines are gone by the time this runs — the implicit whitespace
        // skip ate them — so what is read back is what the skip recorded
        // (`Trivia::comment`), and `take_doc` is a *take*: an item consumes its
        // own prose, so the next one does not inherit it.
        // **The `@` lines stand after the `///` lines and before the
        // declaration** ([ADR-331](../../../../docs/specification/adr/adr-331.md)
        // D1). Any item takes them here; where one may stand is the checker's
        // question (`NK1235`), so a misplaced one is said in words.
        rule item -> Spanned<Item> # "item" @=
            d:doc_here a:attribute* g:grammar_item -> { Spanned::attributed(g, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* s:struct_item -> { Spanned::attributed(s, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* e:enum_item -> { Spanned::attributed(e, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* im:impl_item -> { Spanned::attributed(im, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* t:trait_item -> { Spanned::attributed(t, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* u:use_item -> { Spanned::attributed(u, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* c:comptime_item -> { Spanned::attributed(c, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* i:immutable_item -> { Spanned::attributed(i, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* e:extern_item -> { Spanned::attributed(e, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* i:fn_item -> { Spanned::attributed(i, _state.user().cut(_span), d, a) }
          | d:doc_here a:attribute* t:test_item -> { Spanned::attributed(t, _state.user().cut(_span), d, a) }

        // `@json::Name("createdAt"; case: snake)` (ADR-331 D1, D4): the
        // struct's path, then arguments as a call writes them. `(; case: …)`
        // parses, so that a missing positional argument is the checker's
        // `NK1101` rather than a parse error.
        rule attribute -> Attribute @=
            "@" name:type_name args:attribute_args? -> {
                let (args, config) = args.unwrap_or_default();
                Attribute { name, args, config, span: _state.user().cut(_span) }
            }

        rule attribute_args -> (Vec<Expr>, Vec<ConfigArg>) =
            "(" args:attribute_values? config:config_args? ")" -> {
                (args.unwrap_or_default(), config.unwrap_or_default())
            }

        rule attribute_values -> Vec<Expr> =
            head:attribute_value tail:attribute_value_tail* -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule attribute_value_tail -> Expr = "," e:attribute_value -> { e }

        // **A place is written by its word** (ADR-331 D2-D3), and five of
        // them are the words that start the declarations they name:
        // `@meta::Attribute(field, struct)`.
        rule attribute_value -> Expr =
            KW_STRUCT -> { Expr::Variable(_state.intern("struct"), NodeId::parsed()) }
          | KW_ENUM -> { Expr::Variable(_state.intern("enum"), NodeId::parsed()) }
          | KW_FN -> { Expr::Variable(_state.intern("fn"), NodeId::parsed()) }
          | KW_TRAIT -> { Expr::Variable(_state.intern("trait"), NodeId::parsed()) }
          | KW_IMPL -> { Expr::Variable(_state.intern("impl"), NodeId::parsed()) }
          | e:expr -> { e }

        // **`test "name" { … }`**
        // ([ADR-269](../../../../docs/specification/adr/adr-269.md) D1): where a
        // `fn` may stand, seeing what the package sees. Compiled only by
        // `nikaia test` - `modules` leaves it out of every other build.
        rule test_item -> Item =
            KW_TEST title:STRING body:block -> { Item::Test { name: title, body } }

        // Part III 15.1: `extern { fn getpid() -> i32 }`
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D1), and
        // `extern(library: "sqlite3") { … }` naming the system library the
        // functions come from (13.4,
        // [ADR-324](../../../../docs/specification/adr/adr-324.md) D2, D6).
        //
        // **The declarations are `trait_method`s**, because a signature without
        // a body is the same shape wherever it stands. What differs is how one
        // *reads* - D2 makes an `extern` declaration `sync` and gives it no
        // `throws`, where a trait method without `sync` may pause - and that is
        // the ledger's business rather than the grammar's.
        //
        // **The convention is not written** (D6): it is C's, the only one on
        // every target. `extern "C"` still parses, so that the checker can
        // say `NK1227` with the way out rather than a parse error at a quote.
        //
        // **A block holds two shapes since**
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D7): a
        // signature, and an `opaque type … released by …`. They may interleave
        // freely in the source and are taken apart here, so nothing downstream
        // has to walk a list of two kinds.
        rule extern_item -> Item =
            KW_EXTERN abi:STRING? library:extern_library? "{" members:extern_member* "}"
            -> {
                let mut declarations = Vec::new();
                let mut opaque = Vec::new();
                for member in members {
                    match member {
                        ExternMember::Declared(d) => declarations.push(d),
                        ExternMember::Opaque(o) => opaque.push(o),
                    }
                }
                Item::Extern { abi, library, declarations, opaque }
            }

        // `(library: "sqlite3")`: the one option an `extern` block takes.
        rule extern_library -> String =
            "(" KW_LIBRARY ":" name:STRING ")" -> { name }

        rule extern_member -> ExternMember =
            o:opaque_item -> { ExternMember::Opaque(o) }
          | d:trait_method of:extern_result_of? released:extern_result_released?
                grown:extern_result_grown? len:extern_result_len? -> {
                let mut d = d;
                d.node.ret_of = of;
                d.node.ret_released = released;
                d.node.ret_grown = grown;
                d.node.ret_len = len;
                ExternMember::Declared(d)
            }

        // **`-> Vec[u8]? released by sqlite3_free grown by sqlite3_realloc64
        // len size`** (ADR-c-boundary-v2 D16, D18): memory the caller owns
        // from the call on, the declaration of the same block that gives it
        // back and the one that grows it. `grown` is not reserved, as
        // `released` and `by` are not.
        rule extern_result_released -> Symbol =
            KW_RELEASED KW_BY name:NAME -> { name }

        rule extern_result_grown -> Symbol =
            KW_GROWN KW_BY name:NAME -> { name }

        // **`-> ref Array[u8]? of stmt len sqlite3_column_bytes(stmt, column)`**
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D15,
        // D19): memory a C function hands back, the handle whose memory it is
        // and where its length comes from. Neither word is reserved, as
        // `released` and `by` are not: each means something only here, after
        // an `extern` declaration's result. What follows `len` is read as any
        // expression, so that the checker can say which sources it takes
        // (`NK1407`) rather than the parser stopping at an operator.
        rule extern_result_of -> Symbol =
            KW_OF name:NAME -> { name }

        rule extern_result_len -> Expr =
            KW_LEN source:expr -> { source }

        // **`opaque type T released by f`**
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D7): an
        // address the language never dereferences, whose release is a `cleanup`
        // the compiler runs at the end of its scope (Part I 6.4).
        //
        // **None of the four words is reserved**, and that is deliberate. The
        // grammar is scannerless, so a word only means something where a rule
        // asks for it — and `opaque`, `type`, `released` and `by` are all names
        // a program may want. Reserving a word buys exactly one thing, the
        // sentence a reader who writes it gets
        // ([ADR-298](../../../../docs/specification/adr/adr-298.md) D7), and
        // this position can say that sentence without taking the word away.
        rule opaque_item -> Spanned<OpaqueType> @=
            KW_OPAQUE KW_TYPE name:NAME KW_RELEASED KW_BY released_by:NAME
            -> { Spanned::new(OpaqueType { name, released_by }, _state.user().cut(_span)) }

        // Kap 4.2: behaviour lives in an `impl`, never in the struct.
        // Kap 4.2 and 4.7: `impl User` gives a type behaviour of its own,
        // `impl Summarize for User` gives it a trait's. The trait name comes
        // first and the `for` is what tells the two apart, so the grammar reads
        // a name and only then finds out which form it was in.
        //
        // **An impl may declare its own parameters**
        // ([ADR-rust-traits-v1](../../../../docs/specification/adr/adr-rust-traits-v1.md)
        // D4): `impl[I: Stream] Parser[I] for Fixed`, with the reading a
        // function's brackets have.
        rule impl_item -> Item =
            KW_IMPL generics:generic_list? first:impl_type rest:impl_for_target? words:impl_word*
            "{" entries:impl_entry* "}"
            -> {
                let generics = generics.unwrap_or_default();
                let (methods, types) = body_entries(entries);
                // **The trait's arguments are the first type's**
                // ([ADR-generic-traits-v1](../../../../docs/specification/adr/adr-generic-traits-v1.md)
                // D2): `impl Store[T] for Shelf[T]` names `Store` with `[T]`.
                let (trait_name, trait_args, (target, bounds)) = match rest {
                    Some(t) => (Some(first.0.name), first.0.generics, t),
                    None => (None, Vec::new(), first),
                };
                Item::Impl { trait_name, target, methods, words, bounds, trait_args, generics, types }
            }

        // **An impl fixes each associated type** (ADR-associated-types-v1
        // D2): `type Item = i64` beside its methods.
        rule impl_entry -> BodyEntry<Spanned<Item>, FixedType> =
            KW_TYPE name:NAME "=" ty:type_ref -> { BodyEntry::Type(FixedType { name, ty }) }
          | m:impl_method -> { BodyEntry::Method(m) }

        rule impl_for_target -> (Type, Vec<GenericParam>) = KW_FOR t:impl_type -> { t }

        // **A bound stands in the slot that declares the parameter**
        // ([ADR-295](../../../../docs/specification/adr/adr-295.md) D20):
        // `impl Table[K: Hash + Clone, V]` declares `K` and bounds it, with
        // the reading D7 gives a function's brackets. The type keeps its
        // arguments as `type_ref` reads them; each bounded slot is one
        // `GenericParam`, in source order.
        rule impl_type -> (Type, Vec<GenericParam>) =
            name:type_name [ head:impl_slot tail:impl_slot_tail* ] not("?") -> {
                let mut generics = Vec::new();
                let mut bounds = Vec::new();
                for (ty, (bound, bound_args, fixes)) in std::iter::once(head).chain(tail) {
                    if !bound.is_empty() {
                        bounds.push(GenericParam { name: ty.name, bounds: bound, bound_args, fixes });
                    }
                    generics.push(ty);
                }
                let target = Type {
                    name,
                    generics,
                    is_view: false,
                    is_tuple: false,
                    is_nullable: false,
                    code: nikaia_std::block::Boxed::new(None),
                    count: None,
                    is_mut: false,
                    is_slice: false,
                    either: false,
                    lasting: false,
                };
                (target, bounds)
            }
          | t:type_ref -> { (t, Vec::new()) }

        rule impl_slot -> (Type, (Vec<Symbol>, Vec<Vec<Type>>, Vec<Vec<FixedType>>)) =
            t:type_ref bound:generic_bound? -> { (t, bound.unwrap_or_default()) }

        rule impl_slot_tail -> (Type, (Vec<Symbol>, Vec<Vec<Type>>, Vec<Vec<FixedType>>)) = "," s:impl_slot -> { s }

        // **What a sequence is as a whole**, after the type of an `impl`
        // ([ADR-iterator-v2](../../../../docs/specification/adr/adr-iterator-v2.md)
        // D3): `impl Iterator for Lines replays ends sized { … }`. None of
        // the three is reserved: a word means something only where a rule
        // asks for it, as `opaque`'s words do. Which `impl` may write them,
        // and each at most once, is the checker's (`NK1130`).
        // `resumes(…)` (D9) lists the errors after which the sequence can be
        // asked again, variants or whole types; it is kept as one word,
        // `resumes(A::B, C)`, its names as written.
        rule impl_word -> String =
            "replays" not(ident) -> { "replays".to_text() }
          | "ends" not(ident) -> { "ends".to_text() }
          | "sized" not(ident) -> { "sized".to_text() }
          | "resumes" not(ident) "(" head:type_name tail:impl_resumed_tail* ","? ")" -> {
                let mut names = vec![_state.interner.resolve(head).to_text()];
                for name in tail {
                    names.push(_state.interner.resolve(name).to_text());
                }
                format!("resumes({})", names.join(", "))
            }

        rule impl_resumed_tail -> Symbol = "," n:type_name -> { n }

        // Kap 4.7: `trait Summarize { fn summary(&self) -> String }`.
        //
        // The methods are **signatures**, so the body's `{ … }` is absent and
        // the rule stops at the return type. That is what tells this apart from
        // an `impl` at the grammar level rather than at a later check
        // ([ADR-295](../../../../docs/specification/adr/adr-295.md) D6).
        rule trait_item -> Item =
            vis:kw_pub?
            KW_TRAIT
            name:NAME
            generics:generic_list?
            requires:generic_bound?
            "{" entries:trait_entry* "}"
            -> {
                // `trait Store[T]` (ADR-generic-traits-v1 D1): its parameters
                // read as a function's, bounds included.
                let generics = generics.unwrap_or_default();
                let (methods, types) = body_entries(entries);
                // `trait RtError: Diagnostics` (ADR-required-traits-v1 D1).
                let requires = requires
                    .map(|(bounds, bound_args, fixes)| GenericParam {
                        name,
                        bounds,
                        bound_args,
                        fixes,
                    })
                    .into_iter()
                    .collect();
                Item::Trait { name, methods, is_public: vis.is_some(), generics, requires, types }
            }

        // **A trait declares an associated type** (ADR-associated-types-v1
        // D1): `type Slice: Eq`, a name with the bounds a parameter takes.
        rule trait_entry -> BodyEntry<Spanned<TraitMethod>, GenericParam> =
            KW_TYPE name:NAME bounds:generic_bound? -> {
                let (bounds, bound_args, fixes) = bounds.unwrap_or_default();
                BodyEntry::Type(GenericParam { name, bounds, bound_args, fixes })
            }
          | m:trait_method -> { BodyEntry::Method(m) }

        // A trait's methods are entries too — `Summarize::summary` is how a
        // bound is looked up — so they take their prose the same way
        // ([ADR-307](../../../../docs/specification/adr/adr-307.md) D4).
        rule trait_method -> Spanned<TraitMethod> @=
            d:doc_here
            a:attribute*
            async_before_fn?
            KW_FN
            name:NAME
            generics:generic_list?
            params:fn_params?
            promise_before_the_arrow?
            ret:result_with_from?
            promise:promise_after_the_type
            -> {
                let (ret, ret_from) = ret.unwrap_or_default();
                // A trait method's `sync(f)` is not built: it reads as a method
                // that may pause, which is the promise's weaker side.
                let (sync, _, throws) = promise;
                // Part I 5.1's *Optional Parentheses*, as `fn_head` has them.
                let params = params.unwrap_or_else(FnParams::none);
                Spanned::attributed(TraitMethod {
                    name,
                    generics: generics.unwrap_or_default(),
                    receiver: params.receiver,
                    args: params.args,
                    config: params.config,
                    ret_type: ret,
                    ret_from,
                    is_sync: sync,
                    can_throw: throws,
                    ret_of: None,
                    ret_released: None,
                    ret_grown: None,
                    ret_len: None,
                }, _state.user().cut(_span), d, a)
            }

        // **A method takes its prose too**
        // ([ADR-307](../../../../docs/specification/adr/adr-307.md) D4, D5), and
        // it is the shape a package's surface is mostly made of: a `pub`
        // method's entry is in the ledger under `Type::name`, so a consumer
        // reads it there or nowhere.
        rule impl_method -> Spanned<Item> @=
            d:doc_here a:attribute* f:fn_item -> { Spanned::attributed(f, _state.user().cut(_span), d, a) }

        // **`async` before a function's declaration is read and refused**
        // (`NK2115`, ADR-async-v7 D5): whether a function pauses is inferred.
        // `parse_unrefined` says the refusal once the parse is through, so a
        // reader gets the reason and not a parse error at the word.
        rule async_before_fn -> () @=
            KW_ASYNC peek(KW_FN) -> { _state.user().a_misplaced_async(_span.start, "fn") }

        rule kw_sync -> () = KW_SYNC -> { () }
        rule kw_pub -> () = KW_PUB -> { () }
        // `entry rule file` (ADR-grammar-syntax-v1 D6). A word of the grammar sublanguage,
        // like `rule`: a name everywhere else.
        // Whether it is the `main entry rule`, which a `dsl` block that names
        // no entry runs (ADR-database-v2 D21).
        rule entry_words -> bool =
            KW_MAIN KW_ENTRY -> { true }
          | KW_ENTRY -> { false }

        // **`sync` and `throws` stand after the result type**
        // ([ADR-140](../../../../docs/specification/adr/adr-140.md) D4), which
        // is the order [ADR-277](../../../../docs/specification/adr/adr-277.md)
        // D1 already fixed for a function *type* - one order in a declaration
        // and in a type. Both sides used to parse and the specification wrote
        // both: Part II `fn add(…) sync`, Part III
        // `pub fn read(path: Path) -> Bytes throws`, Part I 7.1
        // `fn fetch_config() throws -> String`.
        //
        // A declaration with **no** result type writes them in the same place,
        // because there is nothing for them to be before or after:
        // `fn tick() sync { … }` is untouched.
        // **`extern` before a function with a body makes it an entry point**
        // C calls ([ADR-284](../../../../docs/specification/adr/adr-284.md) D4,
        // ADR-324 D6). What an entry point may be is the checker's to say.
        rule fn_item -> Item =
            vis:kw_pub?
            exported:kw_extern?
            async_before_fn?
            KW_FN
            head:fn_head
            promise_before_the_arrow?
            ret:result_with_from?
            promise:promise_after_the_type
            body:block
            -> {
                let (name, generics, params) = head;
                let (ret, ret_from) = ret.unwrap_or_default();
                let (sync, sync_by, throws) = promise;
                Item::Fn {
                    name,
                    generics,
                    receiver: params.receiver,
                    args: params.args,
                    config: params.config,
                    spread: params.spread,
                    ret_type: ret,
                    body,
                    is_sync: sync,
                    sync_by,
                    is_public: vis.is_some(),
                    can_throw: throws,
                    is_extern: exported.is_some(),
                    ret_from,
                }
            }

        rule kw_extern -> () = KW_EXTERN -> { () }

        // **A function declared without parameters may omit the parentheses**
        // (Part I 5.1, *Optional Parentheses*): `fn init { … }` is
        // `fn init() { … }`, the way `fn { … }` is a lambda of none. Only a
        // *named* declaration may: the anonymous constructor of Part I 4.2 keeps
        // its `pub fn(…)`, because a bare `pub fn { … }` would read as a lambda
        // standing where an item belongs. The call site is untouched - `init()`
        // is still how the function is called.
        rule fn_head -> (Option<Symbol>, Vec<GenericParam>, FnParams) =
            name:NAME generics:generic_list? params:fn_params? -> {
                (
                    Some(name),
                    generics.unwrap_or_default(),
                    params.unwrap_or_else(FnParams::none),
                )
            }
          | generics:generic_list? params:fn_params -> {
                (None, generics.unwrap_or_default(), params)
            }

        // The refusal, and it needs a rule of its own because the message is
        // the whole point: without it the parser offers `{` where a reader
        // wrote `throws` and says nothing about the order
        // ([ADR-140](../../../../docs/specification/adr/adr-140.md) D4).
        //
        // **The cut sits after the arrow**, so the word alone is not enough to
        // fire it: `fn tick() sync { … }` matches `kw_sync`, finds no `->`,
        // backtracks, and the trailing slot takes the same word one position
        // later. Only a promise *followed by* an arrow is the old form.
        // **`sync` stands before `throws`**, which is the order
        // [ADR-277](../../../../docs/specification/adr/adr-277.md) D6 fixes for
        // a function type and the order
        // [ADR-140](../../../../docs/specification/adr/adr-140.md) D4's own
        // example writes. `fn f() throws sync { … }` used to parse, and only by
        // accident: `throws` took the slot before the arrow and `sync` the one
        // after it, and D4 leaves one slot. The refusal is here because
        // *expected `{`* is what a reader would otherwise get for a form that
        // was legal a version ago.
        rule promise_after_the_type -> (bool, Vec<Symbol>, bool) =
            kw_throws kw_sync fail(
                "`sync` comes before `throws`. Write `sync throws`."
            ) -> { (true, Vec::new(), true) }
          | s:sync_promise? t:kw_throws? -> {
                match s {
                    Some(by) => (by.is_empty(), by, t.is_some()),
                    None => (false, Vec::new(), t.is_some()),
                }
            }

        // **`sync` or `sync(f, g)`** ([ADR-288](../../../../docs/specification/adr/adr-288.md)
        // D4): the second promises that the function pauses only where the
        // lambdas handed to those parameters do.
        rule sync_promise -> Vec<Symbol> =
            kw_sync by:sync_by? -> { by.unwrap_or_default() }

        rule sync_by -> Vec<Symbol> =
            "(" head:NAME tail:sync_by_tail* ")" -> {
                let mut names = vec![head];
                names.extend(tail);
                names
            }

        rule sync_by_tail -> Symbol = "," n:NAME -> { n }

        rule promise_before_the_arrow -> () =
            kw_sync kw_throws? "->" => fail(
                "`sync` comes after the result type. Write `fn f() -> String sync`, \
                 the same order a function type has."
            ) -> { () }
          | kw_throws kw_sync? "->" => fail(
                "`throws` comes after the result type. Write `fn f() -> String throws`, \
                 the same order a function type has."
            ) -> { () }

        // ADR-023 D1: `throws` carries no type list. The specification itself
        // wrote one in four places, so a reader will try it, and a parse error
        // at the type name says nothing about why - it offered `->` and `sync`
        // as if either were the point. The precedent is `trailing_lambda`
        // below: a form that was in the specification deserves a sentence.
        //
        // `not(kw_sync)` because `fn f() throws sync { … }` is legal - `sync`
        // may stand on either side of the return type - and `sync` is an
        // ordinary identifier to `type_ref`.
        rule kw_throws -> () =
            KW_THROWS not(kw_sync) type_refs fail(
                "`throws` doesn't take an error type. Write `throws` on its own: the \
                 compiler works out which errors a function can fail with from what \
                 it calls, so the list never goes out of date."
            ) -> { () }
          | KW_THROWS -> { () }

        // Kap 4.2: `ref mut self`, `ref self`, `self` - the subject, when there
        // is one.
        rule fn_params -> FnParams =
            "(" body:fn_params_body? ")" -> {
                body.unwrap_or_else(FnParams::none)
            }

        rule fn_params_body -> FnParams =
            r:receiver args:fn_arg_def_tail* ","? config:config_zone? -> {
                params_of(Some(r), args, config)
            }
          // **A signature whose parameters are all options writes no `;`**
          // ([ADR-133](../../../../docs/specification/adr/adr-133.md) D1). Tried
          // before the positional list and decided on the token after the type:
          // `bare_config_params` insists on the `= value` that makes a parameter
          // an option, so `fn add(a: i64, b: i64)` fails it at the `,` and the
          // alternative below takes it. Where one zone is empty there is nothing
          // for the separator to stand between.
          | config:bare_config_params -> {
                params_of(None, Vec::new(), Some(ConfigZone::Options(config)))
            }
          | head:fn_arg_def tail:fn_arg_def_tail* ","? config:config_zone? -> {
                let mut args = vec![head];
                args.extend(tail);
                params_of(None, args, config)
            }
          // **And the leading `;` is refused rather than accepted beside it**
          // (D2). Two spellings for one shape would be worse than either alone:
          // the old one would keep appearing in code that reads the old pages,
          // and a reader would wonder what the difference is.
          //
          // The cut is what makes this the message. Without it the alternative
          // fails, the rule backtracks, and `config_zone`'s own `;` arm - the one
          // a *mixed* signature needs - would parse the old form and the sentence
          // would never be read.
          | ";" => fail(
                "This `;` has nothing before it. The `;` separates the main parameters \
                 from the options, so with only options, leave it out: \
                 `fn execute(target_age: i64 = 0)`."
            ) -> {
                params_of(None, Vec::new(), None)
            }

        // Kap 5.1: everything after the `;` is an option. Named at the call,
        // never positional - which is what the separator buys, and why it is a
        // separator rather than a convention about where the flags go.
        //
        // ADR-grammar-build-time-v1 D12 puts one more thing there: `...args: Self::dsl`, the typed
        // spread a DSL driver accepts deferred parameters with. It is tried
        // first because `...` cannot begin an option's name, so a `;` followed
        // by one is unambiguous.
        rule config_zone -> ConfigZone =
            ";" "..." name:NAME ":" "Self::dsl" -> { ConfigZone::Spread(name) }
          | ";" "..." name:NAME ":" fail(
                "A spread parameter is written `...name: Self::dsl`. `Self::dsl` is \
                 the only type it can have."
            ) -> { ConfigZone::Spread(name) }
          | ";" head:config_param tail:config_param_tail* ","? -> {
                let mut params = vec![head];
                params.extend(tail);
                ConfigZone::Options(params)
            }

        rule config_param_tail -> ConfigParam = "," p:config_param -> { p }

        // The options-only list, without the `;`
        // ([ADR-133](../../../../docs/specification/adr/adr-133.md) D1).
        //
        // **Its own rule and not `config_param` reused**, because `config_param`
        // ends in a `fail` for a missing default - the right message *after* a
        // `;`, where a parameter can only be an option, and the wrong one here,
        // where `name: T` with no default is an ordinary subject and the
        // alternative below this one is what should read it. A `fail` outranks
        // the alternatives at its position, so reusing it would have put
        // *a configuration parameter needs a default* on every plain signature
        // that failed for some later reason.
        rule bare_config_params -> Vec<ConfigParam> =
            head:bare_config_param tail:bare_config_param_tail* ","? -> {
                let mut params = vec![head];
                params.extend(tail);
                params
            }

        rule bare_config_param_tail -> ConfigParam = "," p:bare_config_param -> { p }

        rule bare_config_param -> ConfigParam =
            name:NAME ":" ty:type_ref "=" default:option_default -> {
                let (default, default_span) = default;
                ConfigParam { name, ty, default, default_span }
            }

        // The default and where it is written (ADR-option-default-v1 D7).
        rule option_default -> (Expr, Span) @= default:expr -> { (default, _state.user().cut(_span)) }

        // The default is required, and that is what makes this an *option*: a
        // caller may leave it out, and leaving it out is never a question about
        // what the value is. A parameter that must be passed belongs before the
        // `;`.
        rule config_param -> ConfigParam @=
            name:NAME ":" ty:type_ref "=" default:option_default -> {
                let (default, default_span) = default;
                ConfigParam { name, ty, default, default_span }
            }
          | name:NAME ":" ty:type_ref fail(
                "An option after the `;` needs a default value. Write \
                 `name: T = value`, or move the parameter before the `;` if it always \
                 has to be passed."
            ) -> {
                ConfigParam {
                    name,
                    ty,
                    default: Expr::LitBool(false, NodeId::parsed()),
                    default_span: _state.user().cut(_span),
                }
            }

        // A literal, as an option's default once had to be. The default is an
        // expression now (ADR-option-default-v1 D1): evaluated once where the function is
        // declared, and recorded in the ledger as the literal of its value.
        rule literal_expr -> Expr =
            b:bool_lit -> { b }
          | s:str_lit -> { s }
          | c:char_lit -> { c }
          | "-" f:float_lit -> { Expr::Unary { op: UnaryOp::Neg, expr: nikaia_std::block::Boxed::new(f), id: NodeId::parsed() } }
          | f:float_lit -> { f }
          | "-" i:int_lit -> { Expr::Unary { op: UnaryOp::Neg, expr: nikaia_std::block::Boxed::new(i), id: NodeId::parsed() } }
          | i:int_lit -> { i }

        rule receiver -> Receiver =
            KW_REF KW_MUT KW_SELF -> {
                Receiver { is_ref: true, is_mut: true, is_keep: false, maybe_comptime: false }
            }
          | KW_REF KW_SELF -> { Receiver { is_ref: true, is_mut: false, is_keep: false, maybe_comptime: false } }
          // **`self` looks, `mut self` changes the object, `keep self`
          // consumes it** (ADR-views-v5 D1, D2): a bare `self` is lent, as
          // `ref self` is, and `mut self` is what `ref mut self` is.
          | KW_MUT KW_SELF -> { Receiver { is_ref: true, is_mut: true, is_keep: false, maybe_comptime: false } }
          | KW_KEEP KW_SELF -> { Receiver { is_ref: false, is_mut: false, is_keep: true, maybe_comptime: false } }
          // **`comptime? self`: a copy of the method per build-time receiver**
          // (ADR-specialization-1 D1, #4115); the receiver is lent as `self` is.
          | KW_COMPTIME "?" KW_SELF -> {
                Receiver { is_ref: true, is_mut: false, is_keep: false, maybe_comptime: true }
            }
          // Before the bare arm: `self: i64` is a parameter somebody named
          // `self`, and the bare arm would take the word and leave the `: i64`
          // to fail as the *next* parameter - at the colon, with nothing to say.
          // `self` is a reserved word (ADR-298 D1) and the only one the grammar
          // cannot exclude from `NAME`, so this is where declaring one is
          // refused in a position `NAME` never sees.
          //
          // **The colon is consumed and not peeked**, which is the opposite of
          // what ADR-286 D11's import refusals do, and measured both ways: with
          // `peek(":")` - or `peek((KW_SELF ":"))` - the bare arm below reaches
          // just as far and its *"expected `)`"* wins, because a `fail` is high
          // priority and not fatal ("progress before priority"). So the arm has
          // to get further than the alternative, and the cost is the caret: it
          // lands on the type rather than on the word, one token past where a
          // reader would put it. The sentence is what carries the answer.
          | KW_SELF ":" fail(
                "A parameter can't be called `self`. `self` is the value a method is \
                 called on, written `self`, `ref self` or `ref mut self`, without a type."
            ) -> { Receiver { is_ref: true, is_mut: false, is_keep: false, maybe_comptime: false } }
          | KW_SELF -> { Receiver { is_ref: true, is_mut: false, is_keep: false, maybe_comptime: false } }

        // Kap 9.2: use std::fs
        rule use_item -> Item =
            // **Names are not brought in** (ADR-286 D11), and the two forms that
            // try to are worth a sentence rather than a parse error at the brace
            // or the star: both are in every language that has them, so a reader
            // will write one. First, because the arm below matches `use http` and
            // leaves the rest to fail as the next item - at the same place, with
            // nothing to say.
            KW_USE NAME "::" peek("{") fail("`use` can't bring in single names. Write `use http`, and \
                                      `http::Request` where you need it, or \
                                      `use http as h` for a shorter prefix.") -> {
                Item::Import { path: Vec::new(), alias: None }
            }
          | KW_USE NAME "::" peek("*") fail("`use` can't bring in every name at once. Write `use http`, \
                                      and `http::Request` where you need it.") -> {
                Item::Import { path: Vec::new(), alias: None }
            }
          | KW_USE head:NAME tail:path_segment* alias:use_alias? -> {
                let mut path = vec![head];
                path.extend(tail);
                Item::Import { path, alias }
            }

        // `use http as h` (ADR-286 D12): the one thing that record adds rather
        // than refuses, and what makes the qualified-only rule affordable. It
        // shortens the prefix once, in one place, and settles a collision - two
        // libraries that both want to be `http` are the consumer's to name apart.
        rule use_alias -> Symbol = KW_AS n:NAME -> { n }

        // **A segment after `::` may be a reserved word**, and `SEGMENT` rather
        // than `NAME` is what says so. Nothing can be misread there: a segment
        // follows a `::` and no construct begins in that position, so the word
        // is a name whatever else it is elsewhere. `Self::dsl` is the case that
        // requires it - the shadow type of a deferred-parameter DSL is spelled
        // with the keyword (ADR-grammar-build-time-v1 D12, Part II 10.5) - and the general rule is
        // the reason to allow it rather than that one type.
        rule path_segment -> Symbol = "::" n:SEGMENT -> { n }

        // **A name that can only be a name.** `SEGMENT` is `NAME` without the
        // reserved-word check, and it is used exactly where a separator has
        // already decided that what follows is a member: after `::` and after
        // `.`. No construct begins in either position, so a reserved word there
        // is a name whatever it is elsewhere - which is what lets `Self::dsl`
        // (ADR-grammar-build-time-v1 D12) keep its spelling.
        //
        // Everywhere a name is *declared* or stands on its own, `NAME` is what
        // the grammar uses, and that is where the list bites.
        rule SEGMENT -> Symbol = not(digit) n:ident -> { n }

        // --- Structs ---
        //
        // **No attribute stands here** ([ADR-tether-v1](../../docs/specification/adr/adr-tether-v1.md)
        // D1). `@borrowed` used to, asserting that no value of this type ever
        // tethers, and it forbade nothing: the transition it refused does not
        // exist. D2 names `@tethers` as the word that will stand here — a
        // **permission** and not an assertion — and D3 keeps it out of this
        // grammar until the state it permits is built, so a program that writes
        // it gets the parse error listing what is possible.
        //
        // `extern` before it gives it C's layout (ADR-284 D14, ADR-324 D6);
        // what its fields may be is the checker's to say.
        rule struct_item -> Item =
            vis:kw_pub?
            laid_out:kw_extern?
            KW_STRUCT
            name:NAME
            generics:generic_list?
            "{"
            fields:field_defs?
            rules:struct_rule*
            "}"
            -> {
                Item::Struct {
                    name,
                    generics: generics.unwrap_or_default(),
                    fields: fields.unwrap_or_default(),
                    is_public: vis.is_some(),
                    is_extern: laid_out.is_some(),
                    rules,
                }
            }

        // **The type's rule: an `assert` after the fields**
        // ([ADR-369](../../docs/specification/adr/adr-369.md) D1). Any
        // expression parses here; the checker refuses one that is not an
        // `assert(claim)` (`NK1288`), as it says why rather than where the
        // parse stopped. What reads as a field - a name before `:`, `ref` or a
        // type's name - is not taken for a rule, so a field missing its `,` or
        // its `:` keeps the field's message (tests/errors A1, C1).
        rule struct_rule -> Spanned<Expr> @=
            not((NAME ":")) not((NAME KW_REF)) not((NAME NAME))
            e:expr ","? -> { Spanned::new(e, _state.user().cut(_span)) }

        // Kap 4.4. The three shapes the specification shows and no others: a
        // name, a name with positional types, a name with named fields.
        //
        // `extern` before it makes it a tagged union in C's layout (ADR-284
        // D32); what its fields may be is the checker's to say.
        rule enum_item -> Item =
            vis:kw_pub?
            laid_out:kw_extern?
            KW_ENUM name:NAME
            generics:generic_list?
            "{" variants:enum_variants "}"
            -> {
                Item::Enum {
                    name,
                    generics: generics.unwrap_or_default(),
                    variants,
                    is_public: vis.is_some(),
                    is_extern: laid_out.is_some(),
                }
            }

        rule enum_variants -> Vec<EnumVariant> =
            head:enum_variant tail:enum_variant_tail* ","? -> {
                let mut variants = vec![head];
                variants.extend(tail);
                variants
            }

        rule enum_variant_tail -> EnumVariant = "," v:enum_variant -> { v }

        rule enum_variant -> EnumVariant @=
            attributes:attribute* name:NAME "(" types:type_refs ")" -> {
                EnumVariant { name, fields: VariantFields::Tuple(types), attributes, span: _state.user().cut(_span) }
            }
          | attributes:attribute* name:NAME "{" fields:variant_field_defs "}" -> {
                EnumVariant { name, fields: VariantFields::Named(fields), attributes, span: _state.user().cut(_span) }
            }
          | attributes:attribute* name:NAME -> {
                EnumVariant { name, fields: VariantFields::Unit, attributes, span: _state.user().cut(_span) }
            }

        rule field_defs -> Vec<FieldDef> =
            head:field_def tail:field_def_tail* ","? -> {
                let mut fields = vec![head];
                fields.extend(tail);
                fields
            }

        rule field_def_tail -> FieldDef = "," f:field_def -> { f }

        // Kap 9.2: `pub` on a field, which is a different question from `pub`
        // on the struct - a public type may keep its parts to itself, and 9.3
        // says that is the point.
        // `@=` for the span: a diagnostic about a field puts its caret on the
        // field, and the nearest span the walk around it has is a statement's
        // (ADR-298 D4).
        rule field_def -> FieldDef @=
            doc:doc_here attributes:attribute* vis:kw_pub? name:NAME ":" ty:type_ref default:field_default? -> {
                FieldDef { name, ty, is_public: vis.is_some(), span: _state.user().cut(_span), default, attributes, doc }
            }

        // `size: i64 = 50` (ADR-331 D5): the default and where it is written,
        // for the reason an option's has its span (ADR-option-default-v1 D7).
        rule field_default -> FieldDefault =
            "=" default:option_default -> { FieldDefault { value: default.0, span: default.1 } }

        // A variant's fields take no default: a variant is built whole.
        rule variant_field_defs -> Vec<FieldDef> =
            head:variant_field_def tail:variant_field_def_tail* ","? -> {
                let mut fields = vec![head];
                fields.extend(tail);
                fields
            }

        rule variant_field_def_tail -> FieldDef = "," f:variant_field_def -> { f }

        rule variant_field_def -> FieldDef @=
            attribute* name:NAME ":" ty:type_ref "=" fail(
                "A variant's field has no default; only a struct's field may have one \
                 (Part I 4.1). Remove the `= …`."
            ) -> {
                FieldDef { name, ty, is_public: false, span: _state.user().cut(_span), default: None, attributes: Vec::new(), doc: None }
            }
          | attributes:attribute* vis:kw_pub? name:NAME ":" ty:type_ref -> {
                FieldDef { name, ty, is_public: vis.is_some(), span: _state.user().cut(_span), default: None, attributes, doc: None }
            }

        // --- Argumente & Typen ---

        rule fn_arg_list -> Vec<FnArg> =
            "(" args:fn_arg_defs? ")" -> { args.unwrap_or_default() }

        // **A broken list ends in a `,`** (ADR-337 D1): one after the last
        // parameter is allowed, as after the last argument of a call.
        rule fn_arg_defs -> Vec<FnArg> =
            head:fn_arg_def tail:fn_arg_def_tail* ","? -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule fn_arg_def_tail -> FnArg = "," arg:fn_arg_def -> { arg }

        // `mut out: Vec[i64]` is a parameter the callee changes **in place**,
        // and the caller's value is what changes
        // ([ADR-views-v5](../../../../docs/specification/adr/adr-views-v5.md) D3) - which
        // is `&mut self`'s rule held for every parameter. The call shows
        // nothing, exactly as `xs.push(1)` shows nothing.
        // **`_` is a parameter a shape dictates** (ADR-patterns-v1 D6). It still carries
        // its type, because the caller needs it - what `_` says is that this body
        // does not read the value, never that the signature is shorter.
        rule fn_arg_def -> FnArg @=
            // **`keep item: Item`** (ADR-views-v5 D2): the callee keeps the
            // argument. `keep` is no reserved word (D13): when no name follows,
            // this arm fails and `keep: i64` is a parameter called `keep`.
            attributes:attribute* KW_KEEP name:NAME ":" ty:type_ref -> {
                FnArg { name, ty, mutable: false, is_ref: false, keep: true, is_comptime: false, maybe_comptime: false, from_param: None, span: _state.user().cut(_span), attributes }
            }
            // **`comptime? n: i64`** (ADR-specialization-1 D1): a copy per
            // build-time value a call hands it, the function as written for
            // the rest.
          | attributes:attribute* KW_COMPTIME "?" name:NAME ":" ty:type_ref -> {
                FnArg { name, ty, mutable: false, is_ref: false, keep: false, is_comptime: false, maybe_comptime: true, from_param: None, span: _state.user().cut(_span), attributes }
            }
            // **`comptime n: i64`** (ADR-333 D3): the argument is a build-time
            // value and the function is emitted once per value.
          | attributes:attribute* KW_COMPTIME name:NAME ":" ty:type_ref -> {
                FnArg { name, ty, mutable: false, is_ref: false, keep: false, is_comptime: true, maybe_comptime: false, from_param: None, span: _state.user().cut(_span), attributes }
            }
            // **`ref stmt: sqlite3_stmt`** (ADR-c-boundary-v2 D20): a C
            // declaration's claim that the call only reads the handle. Parsed
            // wherever a parameter stands, so the checker can say where it
            // belongs (`NK1406`) rather than the parser stopping at the `:`.
          | attributes:attribute* KW_REF name:NAME ":" ty:type_ref -> {
                FnArg { name, ty, mutable: false, is_ref: true, keep: false, is_comptime: false, maybe_comptime: false, from_param: None, span: _state.user().cut(_span), attributes }
            }
          | attributes:attribute* mutable:kw_mut? name:NAME ":" ty:type_ref from_param:param_from? -> {
                // **`mut p: ref T` is `mut p: T`** (Part I, 6.5): a `ref` in a
                // parameter type only asserts *this is a view*, and a `mut`
                // parameter is passed `ref mut` already, so the word adds
                // nothing (#700 d04).
                let mut ty = ty;
                if mutable.is_some() && ty.is_view && !ty.is_mut {
                    ty.is_view = false;
                }
                FnArg { name, ty, mutable: mutable.is_some(), is_ref: false, keep: false, is_comptime: false, maybe_comptime: false, from_param, span: _state.user().cut(_span), attributes }
            }
          | attributes:attribute* UNDERSCORE ":" ty:type_ref -> {
                FnArg { name: _state.intern("_"), ty, mutable: false, is_ref: false, keep: false, is_comptime: false, maybe_comptime: false, from_param: None, span: _state.user().cut(_span), attributes }
            }
          // **A type in the parameter list** (ADR-type-kinds-v1 D1): `fn schema[T](T)`,
          // a slot the call fills with a type rather than a value. It has no
          // name, and the empty name, which no program can write, is what
          // marks the slot for the checker and the emitter.
          | attributes:attribute* ty:type_ref peek(",") -> {
                FnArg { name: _state.intern(""), ty, mutable: false, is_ref: false, keep: false, is_comptime: false, maybe_comptime: false, from_param: None, span: _state.user().cut(_span), attributes }
            }
          | attributes:attribute* ty:type_ref peek(")") -> {
                FnArg { name: _state.intern(""), ty, mutable: false, is_ref: false, keep: false, is_comptime: false, maybe_comptime: false, from_param: None, span: _state.user().cut(_span), attributes }
            }

        // **`p: text::Pos from a`** (ADR-text-positions-v3 D10): the text
        // parameter a position parameter belongs to, where the body leaves it
        // open among several; the spelling of ADR-views-v5 D32. `from` is no
        // reserved word (D13): it means the source only here, after a
        // parameter's type. The checker holds the name to a text parameter.
        rule param_from -> Symbol =
            KW_FROM name:NAME -> { name }

        rule return_type_arrow -> Type =
            "->" ty:type_ref -> { ty }

        // **`-> String from a | b`** (ADR-views-v5 D8): the parameters the
        // result's views point into, after a declaration's result type. `from`
        // is no reserved word (D13): it means the source only here, after a
        // result type, where no other form may stand.
        rule result_with_from -> (Option<Type>, Vec<Symbol>) =
            ty:return_type_arrow from:result_from? -> { (Some(ty), from.unwrap_or_default()) }

        rule result_from -> Vec<Symbol> =
            KW_FROM head:NAME tail:result_from_tail* -> {
                let mut names = vec![head];
                names.extend(tail);
                names
            }

        rule result_from_tail -> Symbol = "|" name:NAME -> { name }

        // USING [ ] SYNTAX directly for testing
        rule generic_list -> Vec<GenericParam> =
            [ params:generic_params? ] -> { params.unwrap_or_default() }

        rule generic_params -> Vec<GenericParam> =
            head:generic_param tail:generic_param_tail* -> {
                let mut params = vec![head];
                params.extend(tail);
                params
            }

        rule generic_param_tail -> GenericParam = "," p:generic_param -> { p }

        // Kap 4.7: `[T: Summarize]`, and `[T: A + B]` for several
        // ([ADR-295](../../../../docs/specification/adr/adr-295.md) D7).
        //
        // **A projection may be bounded where its parameter is declared**
        // (ADR-associated-types-v1 D4): `[I: Stream, I.Token: AsChar]`, its
        // name kept as one, `I.Token`, as a type names it.
        rule generic_param -> GenericParam =
            name:NAME proj:type_projection? bounds:generic_bound?
            -> {
                let name = match proj {
                    Some(member) => _state.intern(&format!(
                        "{}.{}",
                        _state.interner.resolve(name),
                        _state.interner.resolve(member)
                    )),
                    None => name,
                };
                let (bounds, bound_args, fixes) = bounds.unwrap_or_default();
                GenericParam { name, bounds, bound_args, fixes }
            }

        // **A signature names an associated type through a parameter, `Self`
        // or a type** (ADR-associated-types-v1 D3): the `.Item` of `S.Item`.
        rule type_projection -> Symbol = "." n:SEGMENT -> { n }

        // **A bound takes a path, as every other position that names a type
        // does** ([ADR-295](../../../../docs/specification/adr/adr-295.md) D10):
        // `[H: http::Handler]`, and `[T: A + http::B]` mixes a local and a
        // foreign one. `type_name` is that rule, and reusing it is the record's
        // own sentence — *the grammar's rule for a type name is the rule for a
        // bound's trait name* — so the whole path is interned as one name,
        // exactly as `impl http::Handler for Fixed` already had it.
        //
        // **A bound's trait may take arguments** (ADR-generic-traits-v1 D2,
        // D3): `[S: Store[String]]`, `[M: Map[K, V], K, V]`. They are kept
        // beside the names, one list per bound, empty where it has none.
        //
        // **A bound may fix an associated type by name**
        // (ADR-associated-types-v1 D4): `[S: Source[Item = i64]]`, after the
        // trait's arguments, one list per bound, as the arguments are.
        rule generic_bound -> (Vec<Symbol>, Vec<Vec<Type>>, Vec<Vec<FixedType>>) =
            ":" head:generic_bound_one tail:generic_bound_tail* -> {
                let mut bounds = Vec::new();
                let mut args = Vec::new();
                let mut fixes = Vec::new();
                for (name, of) in std::iter::once(head).chain(tail) {
                    bounds.push(name);
                    let mut written = Vec::new();
                    let mut fixed_here = Vec::new();
                    for (ty, fixed) in of {
                        if let Some(ty) = ty {
                            written.push(ty);
                        }
                        if let Some(fixed) = fixed {
                            fixed_here.push(fixed);
                        }
                    }
                    args.push(written);
                    fixes.push(fixed_here);
                }
                (bounds, args, fixes)
            }

        rule generic_bound_one -> (Symbol, Vec<BoundArg>) =
            n:type_name args:bound_type_args? -> { (n, args.unwrap_or_default()) }

        rule generic_bound_tail -> (Symbol, Vec<BoundArg>) = "+" b:generic_bound_one -> { b }

        rule bound_type_args -> Vec<BoundArg> =
            [ head:bound_arg tail:bound_arg_tail* ","? ] -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule bound_arg_tail -> BoundArg = "," a:bound_arg -> { a }

        rule bound_arg -> BoundArg =
            name:NAME "=" not("=") ty:type_ref -> { (None, Some(FixedType { name, ty })) }
          | ty:type_ref -> { (Some(ty), None) }

        // **`&[u8]` and `&mut [u8]`, what the C boundary lends**
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D5): a run of
        // elements whose length the caller knows and the type does not.
        //
        // **Always behind a `&`**, which is the record's own shape: a bare `[T]`
        // is a value of no size and this language has nowhere to put one. The
        // element goes where a tuple's parts go, so everything that walks a
        // type's arguments walks it.
        //
        // **First**, because the named alternative below begins with the same
        // optional `&` and would take the `&` and then fail on the `[`.
        // **`ref Array[T]` is the run, and the bracket form is gone with the
        // `&`** ([ADR-184](../../../../docs/specification/adr/adr-184.md) D3,
        // D4): `Array[T]` with no count names a run and `ref` makes it a view
        // of one, which is the second alternative below reading its own name.
        // Two spellings for one idea is what that record exists to remove.
        rule type_ref -> Type # "type" =
          // `ref String` is a view marker (Part II, 10.6), not a lifetime - the
          // word is recorded and the emitter decides what it becomes.
            view:amp?
            name:type_name
            proj:type_projection?
            generics:generic_type_args?
            nullable:question?
            -> {
                let mutable = matches!(view, Some(true));
                // `S.Item` is one name, as a path is (ADR-associated-types-v1 D3).
                let name = match proj {
                    Some(member) => _state.intern(&format!(
                        "{}.{}",
                        _state.interner.resolve(name),
                        _state.interner.resolve(member)
                    )),
                    None => name,
                };
                Type {
                    name,
                    generics: generics.unwrap_or_default(),
                    is_view: view.is_some(),
                    is_tuple: false,
                    is_nullable: nullable.is_some(),
                    code: nikaia_std::block::Boxed::new(None),
                    count: None,
                    is_mut: mutable,
                    is_slice: false,
                    either: false,
                    lasting: false,
                }
            }
          // **An integer where a type argument stands**
          // ([ADR-152](../../../../docs/specification/adr/adr-152.md) D1): the
          // `3` of `Array[f64, 3]`. It is an alternative of `type_ref` rather
          // than a second kind of argument, because that is what makes the
          // bracket generic the type language already has carry it — nothing
          // that walks a type's arguments learns a new shape.
          //
          // **The position is free.** No name begins with a digit, so a number
          // here can be nothing else; what a number means where a type is
          // *expected* rather than where an argument stands is the checker's
          // (`NK1135` stays silent, and the type it names is unknown).
          | n:number_lit -> {
                Type {
                    name: _state.intern(&n.0.to_text()),
                    generics: Vec::new(),
                    is_view: false,
                    is_tuple: false,
                    is_nullable: false,
                    code: nikaia_std::block::Boxed::new(None),
                    count: i64::try_from(n.0).ok(),
                    is_mut: false,
                    is_slice: false,
                    either: false,
                    lasting: false,
                }
            }
          // `(A, B)`. The parts go where a named type's arguments go, so
          // everything that walks a type's arguments walks a tuple's parts.
          //
          // `(A, B)?` is a nullable tuple, written as every `T?` (Part I 2.3,
          // ADR-364); it lowers to `Option<(A, B)>`.
          //
          // **`(T)` is `T`** (#1117): parentheses around one type group it,
          // as they group an expression, and make no tuple of one. That is
          // how a function type takes a `?` of its own: `(fn(i64) -> i64)?`
          // is an optional function, where `fn(i64) -> i64?` hands back an
          // optional. A comma may end the list, as `nikaia fmt` writes one
          // over several lines; it makes no tuple of one either.
          | "(" parts:type_refs ","? ")" nullable:question? -> {
                if let [one] = parts.as_slice() {
                    let mut inner = one.clone();
                    inner.is_nullable = inner.is_nullable || nullable.is_some();
                    inner
                } else {
                    Type {
                        name: _state.intern("tuple"),
                        generics: parts,
                        is_view: false,
                        is_tuple: true,
                        is_nullable: nullable.is_some(),
                        code: nikaia_std::block::Boxed::new(None),
                        count: None,
                        is_mut: false,
                        is_slice: false,
                        either: false,
                        lasting: false,
                    }
                }
            }
          // **A parameter may be code**
          // ([ADR-277](../../../../docs/specification/adr/adr-277.md) D6):
          // `fn(Request) -> Response`, with `sync` and `throws` after the
          // result, in the positions a declaration puts them. The parameters go
          // where a tuple's parts go.
          //
          // **The trailing words are greedy**, which settles the one ambiguity
          // D1 does not name: in `fn make() -> fn(i64) -> i64 sync` the `sync`
          // belongs to the *result type*. A function whose own promise is meant
          // writes it before the arrow, which `fn_item` accepts already —
          // `fn make() sync -> fn(i64) -> i64`.
          //
          // **A parameter may be named, and the result may write `from`**
          // (ADR-views-v5 D14): `fn(s: String, n: i64) -> String from s`. The
          // names serve the `from` and the reader; they are not part of the
          // type. `from` is greedy as the trailing words are.
          | KW_FN "(" params:code_params? ")" result:result_with_from?
            s:kw_sync? t:kw_throws? -> {
                let mut param_names = Vec::new();
                let mut generics = Vec::new();
                let mut param_keeps = Vec::new();
                for (name, ty, keeps) in params.unwrap_or_default() {
                    param_names.push(name);
                    generics.push(ty);
                    param_keeps.push(keeps);
                }
                let (result, result_from) = result.unwrap_or_default();
                Type {
                    name: _state.intern("fn"),
                    generics,
                    is_view: false,
                    is_tuple: false,
                    is_nullable: false,
                    code: nikaia_std::block::Boxed::new(Some(Code {
                        result: nikaia_std::block::Boxed::new(result),
                        is_sync: s.is_some(),
                        can_throw: t.is_some(),
                        param_names,
                        result_from,
                        param_keeps,
                    })),
                    count: None,
                    is_mut: false,
                    is_slice: false,
                    either: false,
                    lasting: false,
                }
            }

        // **The `&`, and whether a `mut` followed it**
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D5). `&mut T`
        // is a view the callee may write through, and the C boundary is the one
        // place this language writes one: a parameter's mutability is otherwise
        // the word in front of its *name*
        // ([ADR-views-v5](../../../../docs/specification/adr/adr-views-v5.md) D3).
        //
        // **`ref` is the word and `&` is the spelling it replaces**
        // ([ADR-184](../../../../docs/specification/adr/adr-184.md) D1). Both
        // parse while the corpus moves; D4 is where the second one leaves.
        rule amp -> bool = KW_REF m:kw_mut? -> { m.is_some() }

        // Part I 2.3: the trailing `?` that makes a type nullable. It comes
        // last, after the arguments, so `Vec[i64]?` is a nullable list and not
        // a list of nullables - which is `Vec[i64?]`.
        rule question -> () = "?" -> { () }

        // USING [ ] SYNTAX directly for testing
        rule generic_type_args -> Vec<Type> =
            [ args:type_refs? ] -> { args.unwrap_or_default() }

        // A type may be named by a path: `postgres::Connection`, `html::Raw`.
        //
        // The whole path is interned as one name, because that is what the name
        // *is* to a compiler that lowers name for name (ADR-grammar-lowering-v1 D2) - nothing
        // here resolves a module, and a path can therefore never collide with a
        // struct this file declares, which is correct.
        rule type_name -> Symbol =
            head:NAME tail:path_segment* -> {
                if tail.is_empty() {
                    head
                } else {
                    let mut path = String::new();
                    path.push_str(_state.interner.resolve(head));
                    for segment in tail {
                        path.push_str("::");
                        path.push_str(_state.interner.resolve(segment));
                    }
                    _state.intern(&path)
                }
            }

        rule type_refs -> Vec<Type> =
            head:type_ref tail:type_ref_tail* -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule type_ref_tail -> Type = "," t:type_ref -> { t }

        // **A function type keeps a parameter's `mut`** (Part I, *code
        // parameters*; #1134): `fn(mut S)` lends the argument at each call as a
        // `mut` parameter of a named function is lent. The word is recorded
        // as `is_mut` without `is_view`, which no other position writes.
        // `fn(keep r: Row)` keeps what it is handed (Part I §C, #1466); a
        // plain parameter is lent (ADR-views-v5 D2). `keep` is no reserved
        // word: `fn(keep: i64)` names a parameter `keep`, so the plain arm
        // follows.
        rule code_params -> Vec<(Option<Symbol>, Type, bool)> =
            head:code_param tail:code_param_tail* -> {
                let mut params = vec![head];
                params.extend(tail);
                params
            }

        rule code_param_tail -> (Option<Symbol>, Type, bool) = "," t:code_param -> { t }

        rule code_param -> (Option<Symbol>, Type, bool) =
            KW_KEEP n:code_param_name? t:type_ref -> { (n, t, true) }
          | m:kw_mut? n:code_param_name? t:type_ref -> {
                let mut t = t;
                if m.is_some() {
                    t.is_mut = true;
                }
                (n, t, false)
            }

        // `s:` in `fn(s: String)` (ADR-views-v5 D14). The `not(":")` keeps a
        // path's `::` (`fn(collections::BTreeSet[i64])`) a type.
        rule code_param_name -> Symbol = n:NAME ":" not(":") -> { n }

        // --- Part II, Kapitel 10: Grammatiken ---

        rule grammar_item -> Item =
            // **`pub grammar` offers every entry to other packages**
            // (ADR-grammar-syntax-v1 D6, #520), as a `pub enum` offers its variants.
            KW_PUB KW_GRAMMAR name:NAME
            "{" rules:grammar_rule* "}"
            -> { Item::Grammar(GrammarDef { name, rules, public: true, closed: Vec::new() }) }
          | KW_GRAMMAR name:NAME
            "{" rules:grammar_rule* "}"
            -> { Item::Grammar(GrammarDef { name, rules, public: false, closed: Vec::new() }) }

        rule grammar_rule -> GrammarRule @=
            // **A rule is not `pub` on its own** (ADR-grammar-syntax-v1 D6): whether the
            // program may enter it is what `entry` says, and offering a
            // grammar to other packages is `pub grammar`'s, for all its
            // entries at once.
            stream_attr? frame_attr? KW_PUB KW_RULE
            fail("A rule isn't `pub` on its own. Write `entry rule` for a rule the \
                  program calls; a grammar's entries are offered to other packages \
                  together, by `pub grammar`.") -> {
                GrammarRule {
                    name: _state.intern(""),
                    is_entry: false,
                    is_main: false,
                    stream: false,
                    frame: None,
                    ret_type: None,
                    label: None,
                    alts: Vec::new(),
                    span: _state.user().cut(_span),
                    args: Vec::new(),
                    config: Vec::new(),
                    generics: Vec::new(),
                    copied_for: Vec::new(),
                    unread: Vec::new(),
                }
            }
          // **Only an entry streams** (ADR-grammar-typed-read-v2 D7): the items are
          // handed to the caller, and only an entry has one.
          | stream_attr frame_attr? KW_RULE
            fail("Only an entry can be `@stream`: its items are handed to the \
                  program's `for`, and only an entry is called by the program. \
                  Write `@stream entry rule`.") -> {
                GrammarRule {
                    name: _state.intern(""),
                    is_entry: false,
                    is_main: false,
                    stream: false,
                    frame: None,
                    ret_type: None,
                    label: None,
                    alts: Vec::new(),
                    span: _state.user().cut(_span),
                    args: Vec::new(),
                    config: Vec::new(),
                    generics: Vec::new(),
                    copied_for: Vec::new(),
                    unread: Vec::new(),
                }
            }
          | stream_attr
            frame:frame_attr?
            entry:entry_words
            KW_RULE
            name:NAME
            generics:generic_list?
            values:fn_params?
            ret:return_type_arrow?
            label:rule_label?
            "="
            alts:g_stream_alts
            -> {
                let values = values.unwrap_or_else(FnParams::none);
                GrammarRule {
                    name,
                    is_entry: true,
                    is_main: entry,
                    stream: true,
                    frame,
                    ret_type: ret,
                    label,
                    alts,
                    span: _state.user().cut(_span),
                    args: values.args,
                    config: values.config,
                    generics: generics.unwrap_or_default(),
                    copied_for: Vec::new(),
                    unread: Vec::new(),
                }
            }
          | frame:frame_attr?
            entry:entry_words?
            KW_RULE
            name:NAME
            generics:generic_list?
            values:fn_params?
            ret:return_type_arrow?
            label:rule_label?
            "="
            alts:g_alts
            -> {
                // **A rule takes values as a function does** (ADR-grammar-syntax-v1
                // D12), Subject ; Config; a receiver has nothing to stand for.
                let values = values.unwrap_or_else(FnParams::none);
                GrammarRule {
                    name,
                    is_entry: entry.is_some(),
                    is_main: entry == Some(true),
                    stream: false,
                    frame,
                    ret_type: ret,
                    label,
                    alts,
                    span: _state.user().cut(_span),
                    args: values.args,
                    config: values.config,
                    // **A rule may take types** (ADR-grammar-typed-read-v2 D1), in
                    // brackets before its values: `rule Value[T] -> T`.
                    generics: generics.unwrap_or_default(),
                    copied_for: Vec::new(),
                    unread: Vec::new(),
                }
            }

        // `rule expr -> Expr # "expression" = …`: what the rule is called when
        // it fails where it began. Spelled as the backend spells it, because
        // the lowering is name for name (ADR-grammar-lowering-v1 D2) and a second spelling for
        // the same thing would be one more thing to know.
        rule rule_label -> String = "#" text:STRING -> { text }

        // **`@stream`** (ADR-grammar-typed-read-v2 D7): the entry hands its items over one
        // at a time. Its body is the repetition alone, as a `par_fold` is
        // the whole of its rule: no list is built for an action to read.
        rule stream_attr -> () = "@stream" -> { () }

        // **An `@stream` entry's body may end without an action**: its
        // elements stop where the next rule begins. An action written there
        // is parsed, and refused by the checker with `NK1349`.
        rule g_stream_alts -> Vec<GrammarAlt> =
            head:g_stream_alt tail:g_stream_alt_tail* -> {
                let mut alts = vec![head];
                alts.extend(tail);
                alts
            }

        rule g_stream_alt_tail -> GrammarAlt = "|" a:g_stream_alt -> { a }

        rule g_stream_alt -> GrammarAlt =
            pattern:g_stream_seq action:g_stream_action? -> {
                GrammarAlt { pattern, action }
            }

        rule g_stream_action -> Block = "->" b:block -> { b }

        rule g_stream_seq -> Spanned<Pattern> @=
            head:g_stream_elem tail:g_stream_elem* -> {
                if tail.is_empty() {
                    head
                } else {
                    let mut parts = vec![head];
                    parts.extend(tail);
                    Spanned::new(Pattern::Seq(parts), _state.user().cut(_span))
                }
            }

        rule g_stream_elem -> Spanned<Pattern> = not(g_rule_starts) e:g_elem -> { e }

        // Each arm hands back a `0` nothing reads: an alternation without
        // actions generates a unit per arm, which `clippy::unused_unit`
        // refuses (see `RESERVED`).
        rule g_rule_starts -> u8 =
            KW_RULE -> { 0 }
          | KW_ENTRY -> { 0 }
          | KW_MAIN KW_ENTRY -> { 0 }
          | KW_PUB -> { 0 }
          | "@frame" -> { 0 }
          | "@stream" -> { 0 }

        // ADR-grammar-parallel-v1 D1: the attribute is keyed. `@frame`, `@frame(boundary: "\n")`,
        // `@frame(boundary: "\n", unchecked)`; the positional form is withdrawn,
        // so that every future cut-point key (quote, start, escape, scan) has
        // room without changing what the existing ones mean.
        rule frame_attr -> FrameAttr =
            "@frame" args:frame_args? -> {
                args.unwrap_or_else(FrameAttr::bare)
            }

        rule frame_args -> FrameAttr =
            "(" head:frame_arg tail:frame_arg_tail* ")" -> {
                let mut attr = head;
                for a in tail {
                    if a.boundary.is_some() { attr.boundary = a.boundary; }
                    attr.unchecked = attr.unchecked || a.unchecked;
                }
                attr
            }

        rule frame_arg_tail -> FrameAttr = "," a:frame_arg -> { a }

        rule frame_arg -> FrameAttr =
            KW_BOUNDARY ":" b:STRING -> {
                FrameAttr { boundary: Some(b), unchecked: false }
            }
          | KW_UNCHECKED -> {
                FrameAttr { boundary: None, unchecked: true }
            }

        rule g_alts -> Vec<GrammarAlt> =
            head:g_alt tail:g_alt_tail* -> {
                let mut alts = vec![head];
                alts.extend(tail);
                alts
            }

        rule g_alt_tail -> GrammarAlt = "|" a:g_alt -> { a }

        // **The action stands after an arrow**: `pattern -> { action }`
        // ([ADR-grammar-syntax-v1](../../../../docs/specification/adr/adr-grammar-syntax-v1.md)
        // D9, Part II 10.8). Without the arrow a brace
        // after a pattern was a bound or an action by one space alone, and with
        // values in a bound (`" "{m}`) both readings would be programs.
        //
        // An action block is required today (Part II, 10.1, note) - with one
        // exception that is not an omission: a `par_fold` must be the whole
        // body of its rule (ADR-grammar-parallel-v1 D2), so there is nothing for an action to
        // add. The emitter supplies the binding such a rule needs.
        //
        // **The form without the arrow is refused by name** and not by
        // *expected `->`*, with the caret on the brace the arrow goes in front of.
        rule g_alt -> GrammarAlt =
            // **A `match` on a kind chooses the pattern** (ADR-grammar-typed-read-v2 D2):
            // the alternative is the arm the type takes, chosen per copy.
            c:g_choose -> {
                GrammarAlt { pattern: c, action: None }
            }
            // **A fold first**: `par_fold` and `fold` are words of this
            // sublanguage and never a rule's name, and a fold with the wrong
            // count is told so at the call rather than at the rule's end.
          | f:g_fold -> {
                GrammarAlt { pattern: f, action: None }
            }
          | p:g_seq "->" action:block -> {
                GrammarAlt { pattern: p, action: Some(action) }
            }
          // **An arrow in the middle of a pattern** is most often the commit
          // point written with the wrong arrow: `a:B -> C -> { 1 }`.
          | p:g_seq "->" fail(
                "A pattern can't contain `->` except in front of its action. \
                 To commit to this alternative once what comes before has matched, write `=>`."
            ) -> {
                GrammarAlt { pattern: p, action: None }
            }
          // **A body that ends without its action** (Part II 10.1, ADR-grammar-syntax-v1
          // D9): only an `@stream` entry and a `par_fold` go without one.
          | p:g_seq peek(g_body_ends) fail(
                "This rule's body ends without an action: write `pattern -> { action }`. \
                 Only an `@stream` entry or a `par_fold` goes without one."
            ) -> {
                GrammarAlt { pattern: p, action: None }
            }
          | p:g_seq peek("{") fail(
                "An action stands after an arrow: write `pattern -> { action }`."
            ) -> {
                // Never reached: `fail` has already ended the alternative. The
                // binding is here because the action has to be well-typed.
                GrammarAlt { pattern: p, action: None }
            }

        // **`match T::kind { Kind => alternatives … }`** in a rule body
        // ([ADR-grammar-typed-read-v2](../../../../docs/specification/adr/adr-grammar-typed-read-v2.md)
        // D2, D6, Part II 10.8): each arm names a kind as an arm of a `match`
        // on a kind does (ADR-type-kinds-v1 D4), and holds alternatives with their own
        // actions; `refuse("why")` there needs none. The value is a
        // `head_expr` for `match_expr`'s reason. Which arm a copy keeps, and
        // whether the value is known while building (`NK1310`), is
        // `grammar_types.nika`'s.
        rule g_choose -> Spanned<Pattern> @=
            KW_MATCH value:head_expr "{" arms:g_arm+ "}" -> {
                Spanned::new(Pattern::Choose { value, arms }, _state.user().cut(_span))
            }

        rule g_arm -> GrammarArm @=
            pattern:match_pattern "=>" alts:g_arm_alts ","? -> {
                GrammarArm { pattern, alts, span: _state.user().cut(_span) }
            }

        rule g_arm_alts -> Vec<GrammarAlt> =
            head:g_arm_alt tail:g_arm_alt_tail* -> {
                let mut alts = vec![head];
                alts.extend(tail);
                alts
            }

        rule g_arm_alt_tail -> GrammarAlt = "|" a:g_arm_alt -> { a }

        rule g_arm_alt -> GrammarAlt =
            c:g_choose -> {
                GrammarAlt { pattern: c, action: None }
            }
          | p:g_arm_seq "->" action:block -> {
                GrammarAlt { pattern: p, action: Some(action) }
            }
          | p:g_arm_seq -> {
                GrammarAlt { pattern: p, action: None }
            }

        // **An arm's pattern ends where the next arm begins**: arms stand one
        // after another with no separator, so `Kind =>`, `Kind(A, B) =>` or
        // `else =>` starts the next arm, and a cut right after a rule's name
        // in an arm is written in parentheses, `(Key) =>`.
        rule g_arm_seq -> Spanned<Pattern> @=
            head:g_elem tail:g_arm_elem_tail* -> {
                if tail.is_empty() {
                    head
                } else {
                    let mut parts = vec![head];
                    parts.extend(tail);
                    Spanned::new(Pattern::Seq(parts), _state.user().cut(_span))
                }
            }

        rule g_arm_elem_tail -> Spanned<Pattern> = not(g_arm_head) e:g_elem -> { e }

        rule g_arm_head =
            KW_ELSE "=>" -> { () }
          | UNDERSCORE "=>" -> { () }
          | NAME g_arm_head_path* g_arm_head_parts? "=>" -> { () }

        rule g_arm_head_path = "::" NAME -> { () }

        rule g_arm_head_parts = "(" g_arm_head_part g_arm_head_part_tail* ")" -> { () }

        rule g_arm_head_part_tail = "," g_arm_head_part -> { () }

        rule g_arm_head_part = UNDERSCORE -> { () } | NAME -> { () }

        rule g_seq -> Spanned<Pattern> @=
            head:g_elem tail:g_elem_tail* -> {
                if tail.is_empty() {
                    // One element is its own span, not the sequence's.
                    head
                } else {
                    let mut parts = vec![head];
                    parts.extend(tail);
                    Spanned::new(Pattern::Seq(parts), _state.user().cut(_span))
                }
            }

        // **A body stops where the next rule begins** (#1550), as an
        // `@stream` body does: without that, a body that lacks its action
        // read `rule name` as two more elements and was refused at the next
        // rule's `->`.
        rule g_elem_tail -> Spanned<Pattern> = not(g_rule_starts) e:g_elem -> { e }

        rule g_body_ends -> u8 = r:g_rule_starts -> { r } | "}" -> { 0 }

        rule g_elem -> Spanned<Pattern> =
            c:g_cut -> { c }
          | b:g_bind -> { b }
          | p:g_postfix -> { p }

        // Part II, 10.1: the commit point. Once passed, a later failure is an
        // error rather than a reason to try the next alternative.
        rule g_cut -> Spanned<Pattern> @= "=>" -> { Spanned::new(Pattern::Cut, _state.user().cut(_span)) }

        rule g_bind -> Spanned<Pattern> @=
            // **`x:[ p ]` binds what `p` yields** (Part II 10.8, #3854); a
            // repeat or a bound after it makes it an element of a list, as below.
            name:NAME ":" d:g_delimited not(g_repeat) not("{") -> {
                let (open, p, close) = d;
                delimited_pattern(open, p, close, Some(name), _state.user().cut(_span))
            }
          | name:NAME ":" p:g_postfix -> {
                Spanned::new(Pattern::Bind { name, pat: nikaia_std::block::Boxed::new(p) }, _state.user().cut(_span))
            }

        rule g_postfix -> Spanned<Pattern> @=
            // **A bound is an expression** (ADR-grammar-syntax-v1 D13): integers
            // written out stay a `Repeat`, anything else is `Counted`.
            a:g_atom "{" low:expr high:g_bound_high? "}" -> {
                let (comma, high) = match high {
                    Some(h) => (true, h),
                    None => (false, None),
                };
                counted_pattern(a, low, comma, high, _state.user().cut(_span))
            }
          | a:g_atom rep:g_repeat? -> {
                match rep {
                    Some(r) => Spanned::new(Pattern::Repeat { pat: nikaia_std::block::Boxed::new(a), rep: r }, _state.user().cut(_span)),
                    None => a,
                }
            }

        // ADR-grammar-syntax-v1 D11: a bounded repetition is how a format states a fixed
        // width. `*` and `+` say "unbounded" and mean it.
        rule g_repeat -> Repeat =
            "*" -> { Repeat::Star }
          | "+" -> { Repeat::Plus }
          | "?" -> { Repeat::Optional }

        // `, m` or `,` alone, after a bound's first value.
        // A brace there opens no block: `{1, { 1 }` is a bound left open.
        rule g_bound_high -> Option<Expr> = "," not("{") high:expr? -> { high }
          | "," -> { None }

        rule g_atom -> Spanned<Pattern> @=
            f:g_fold -> { f }
          | g:g_guard -> { g }
          | s:STRING -> { Spanned::new(Pattern::Literal(s), _state.user().cut(_span)) }
          | g:g_group -> { g }
          | d:g_delimited -> {
                let (open, p, close) = d;
                delimited_pattern(open, p, close, None, _state.user().cut(_span))
            }
          | m:g_members -> { m }
          | r:g_ref -> { r }

        // **`[ p ]`, `paren( p )`: the delimiter around `p` in the input**
        // (Part II 10.8, #3854); `tree_build`'s `delimited_pattern` reads it
        // as the group `( "[" p "]" )`, so the labels inside are the action's.
        rule g_delimited -> (String, Spanned<Pattern>, String) =
            "[" p:g_choice "]" -> { ("[".to_text(), p, "]".to_text()) }
          | "paren" not(ident) "(" p:g_choice ")" -> { ("(".to_text(), p, ")".to_text()) }

        // **`members[S](key, value, sep; null: N, unknown: U)`**
        // ([ADR-grammar-typed-read-v2](../../../../docs/specification/adr/adr-grammar-typed-read-v2.md)
        // D3, Part II 10.8): `value` is a rule with `_` for its type, applied
        // with each field's type; the options name rules. The fields are
        // filled by the copy for a known `S` (`grammar_types.nika`). `name:`
        // names a build-time function over a `meta::Field` (D4).
        rule g_members -> Spanned<Pattern> @=
            "members" not(ident) "[" => ty:type_ref "]" "(" key:g_choice "," value:g_members_value ","
            sep:g_choice options:g_members_options? ","? ")" -> {
                let mut null = None;
                let mut unknown = None;
                let mut name = None;
                for option in options.unwrap_or_default() {
                    match option {
                        MembersOption::Null(r) => null = Some(r),
                        MembersOption::Unknown(r) => unknown = Some(r),
                        MembersOption::Name(r) => name = Some(r),
                    }
                }
                Spanned::new(
                    Pattern::Members {
                        ty,
                        key: nikaia_std::block::Boxed::new(key),
                        value: nikaia_std::block::Boxed::new(value),
                        sep: nikaia_std::block::Boxed::new(sep),
                        on_null: nikaia_std::block::Boxed::new(null),
                        on_unknown: nikaia_std::block::Boxed::new(unknown),
                        on_name: name,
                        fields: Vec::new(),
                    },
                    _state.user().cut(_span),
                )
            }

        // The value rule and the rules of `null:` and `unknown:` are called
        // with values as any rule is (ADR-grammar-syntax-v1 D12).
        rule g_members_value -> Spanned<Pattern> @=
            name:NAME "[" UNDERSCORE "]" values:called? -> {
                members_rule(name, values, _state.user().cut(_span))
            }

        rule g_members_rule -> Spanned<Pattern> @=
            name:NAME values:called? -> { members_rule(name, values, _state.user().cut(_span)) }

        rule g_members_options -> Vec<MembersOption> =
            ";" head:g_members_option tail:g_members_option_tail* -> {
                let mut all = vec![head];
                all.extend(tail);
                all
            }

        rule g_members_option_tail -> MembersOption = "," o:g_members_option -> { o }

        rule g_members_option -> MembersOption =
            KW_NULL ":" r:g_members_rule -> { MembersOption::Null(r) }
          | "unknown" not(ident) ":" r:g_members_rule -> { MembersOption::Unknown(r) }
          | "name" not(ident) ":" r:NAME -> { MembersOption::Name(r) }

        rule g_group -> Spanned<Pattern> @=
            "(" p:g_choice ")" -> {
                Spanned::new(Pattern::Group(nikaia_std::block::Boxed::new(p)), _state.user().cut(_span))
            }

        // **`if(cond)`, `if(cond, "what was expected")`** (ADR-grammar-syntax-v1 D14).
        rule g_guard -> Spanned<Pattern> @=
            KW_IF "(" => cond:expr expected:g_guard_expected? ")" -> {
                Spanned::new(Pattern::Guard { cond, expected }, _state.user().cut(_span))
            }

        rule g_guard_expected -> String = "," text:STRING -> { text }

        // **A built-in takes patterns, a rule of the grammar values**
        // (ADR-grammar-syntax-v1 D12): `until(";")`, `list(item, sep)`, but
        // `Block(n + 1; c: Ctx::BlockOut)`. The words of Part II 10.8 that take
        // arguments are the built-ins; every other name is a rule.
        rule g_ref -> Spanned<Pattern> @=
            name:G_BUILTIN generics:generic_type_args? args:g_args? -> {
                let (args, config) = args.unwrap_or_default();
                Spanned::new(
                    Pattern::Ref {
                        name,
                        generics: generics.unwrap_or_default(),
                        args,
                        config,
                    },
                    _state.user().cut(_span),
                )
            }
          // **A built-in takes no type arguments** (Part II 10.8, #3967):
          // after `raw_ident`, `eof`, … a `[` begins a bracket element, so
          // `raw_ident [ raw_ident ]` is two elements. `dec[T](p)` is the one
          // built-in with a type argument, read above.
          | name:G_PLAIN_BUILTIN values:called -> {
                let (args, config) = values;
                Spanned::new(
                    Pattern::Call { name, generics: Vec::new(), args, config },
                    _state.user().cut(_span),
                )
            }
          | name:G_PLAIN_BUILTIN -> {
                Spanned::new(
                    Pattern::Ref { name, generics: Vec::new(), args: Vec::new(), config: Vec::new() },
                    _state.user().cut(_span),
                )
            }
          | name:NAME generics:generic_type_args? values:called -> {
                let (args, config) = values;
                Spanned::new(
                    Pattern::Call { name, generics: generics.unwrap_or_default(), args, config },
                    _state.user().cut(_span),
                )
            }
          | name:NAME generics:generic_type_args? -> {
                Spanned::new(
                    Pattern::Ref {
                        name,
                        generics: generics.unwrap_or_default(),
                        args: Vec::new(),
                        config: Vec::new(),
                    },
                    _state.user().cut(_span),
                )
            }

        rule G_BUILTIN -> Symbol = peek(G_BUILTIN_WORD) n:NAME -> { n }

        // The built-ins of Part II 10.8 that take no patterns as arguments and
        // no type arguments (`check_grammar.nika`'s `grammar_built_ins`, less
        // `G_BUILTIN_WORD`, `members`, `fold` and `par_fold`).
        rule G_PLAIN_BUILTIN -> Symbol = peek(G_PLAIN_BUILTIN_WORD) n:NAME -> { n }

        rule G_PLAIN_BUILTIN_WORD =
            ("here" | "same_line" | "ident" | "raw_ident" | "string" | "char" | "any"
             | "digit" | "alpha1" | "hex_digit" | "multispace0" | "multispace1"
             | "line_ending" | "empty" | "eof" | "frame_end" | "refuse" | "byte" | "WS"
             | "i32" | "i64" | "u8" | "u32" | "u64" | "f32" | "f64") not(ident)
            -> { () }

        rule G_BUILTIN_WORD =
            ("until" | "text" | "bytes" | "peek" | "not" | "list" | "dec" | "span"
             | "count" | "recover" | "paren" | "fail" | "intern") not(ident)
            -> { () }

        // A trailing comma is accepted, as in every other list: `nikaia fmt`
        // writes one where it puts the arguments one per line. After a `;`
        // the options: `until(t; max: n)` and `until(t; keep: n)` are the
        // built-in's (ADR-grammar-until-bound-v1); the check refuses them
        // anywhere else.
        rule g_args -> (Vec<Spanned<Pattern>>, Vec<ConfigArg>) =
            "(" head:g_choice tail:g_arg_tail* ","? config:config_args? ")" -> {
                let mut args = vec![head];
                args.extend(tail);
                (args, config.unwrap_or_default())
            }

        rule g_arg_tail -> Spanned<Pattern> = "," p:g_choice -> { p }

        rule g_choice -> Spanned<Pattern> @=
            head:g_seq tail:g_choice_tail* -> {
                if tail.is_empty() {
                    head
                } else {
                    let mut parts = vec![head];
                    parts.extend(tail);
                    Spanned::new(Pattern::Choice(parts), _state.user().cut(_span))
                }
            }

        rule g_choice_tail -> Spanned<Pattern> = "|" p:g_seq -> { p }

        // ADR-grammar-parallel-v1 D2: parallel parsing is a frame plus a monoid. `fold` is the
        // accumulator; the merge is what makes it parallelisable, and asking
        // for it is how the user says a different chunk count is the same
        // answer to them.
        rule g_fold -> Spanned<Pattern> @=
            // **Committed at the parenthesis**: `par_fold(` and `fold(` are
            // nothing but a fold, so a wrong argument count is said at the
            // call, and not as *expected `->`* where the rule's reading
            // finally gave up a line later.
            KW_PAR_FOLD "(" => spec:par_fold_args -> { Spanned::new(spec, _state.user().cut(_span)) }
          | KW_FOLD "(" => spec:fold_args -> { Spanned::new(spec, _state.user().cut(_span)) }

        // The rule is a name or a call with its types and values (Part II
        // 10.7, #3282, #5940): `fold(Item[T](2), init, step)`.
        rule par_fold_args -> Pattern =
            r:NAME generics:generic_type_args? values:called? ","
            init:expr ","
            step:expr ","
            merge:expr
            config:config_args? ")"
            -> {
                let (args, options) = values.unwrap_or_default();
                Pattern::Fold(FoldSpec {
                    parallel: true,
                    rule: r,
                    generics: generics.unwrap_or_default(),
                    args,
                    options,
                    init,
                    step,
                    merge: Some(merge),
                    config: config.unwrap_or_default(),
                })
            }
          // Read to the closing parenthesis, so this is the reading that got
          // furthest and its sentence is the one said.
          | _args:until(")") fail(
                "`par_fold` takes four arguments. Write `par_fold(Rule, init, step, merge)`: \
                 the rule each chunk is read with, the starting value, how one item joins it, \
                 and how two chunks' results join."
            ) -> {
                // Never reached: `fail` has already ended the alternative.
                Pattern::Literal(String::new())
            }

        rule fold_args -> Pattern =
            r:NAME generics:generic_type_args? values:called? ","
            init:expr ","
            step:expr ")"
            -> {
                let (args, options) = values.unwrap_or_default();
                Pattern::Fold(FoldSpec {
                    parallel: false,
                    rule: r,
                    generics: generics.unwrap_or_default(),
                    args,
                    options,
                    init,
                    step,
                    merge: None,
                    config: Vec::new(),
                })
            }
          // Read to the closing parenthesis, so this is the reading that got
          // furthest and its sentence is the one said.
          | _args:until(")") fail(
                "`fold` takes three arguments. Write `fold(Rule, init, step)`: the rule each \
                 item is read with, the starting value, and how one item joins it."
            ) -> {
                Pattern::Literal(String::new())
            }

        // --- Statements & Blocks ---

        rule block -> Block =
            "{" stmts:stmt_list "}" -> { Block { stmts } }

        // A statement's own `;`, remembered so that the next statement may
        // follow it on the same line.
        rule semi -> () @=
            ";" -> { _state.user().semi(_span.start) }

        rule stmt_list -> Vec<Spanned<Stmt>> =
            first:stmt? rest:next_stmt* -> {
                let mut stmts: Vec<Spanned<Stmt>> = first.into_iter().collect();
                stmts.extend(rest);
                stmts
            }

        // **A statement begins a line** (Part I 3.1): only the first of a
        // block may stand on the line of its `{`.
        rule next_stmt -> Spanned<Stmt> =
            new_line s:stmt -> { s }

        rule stmt -> Spanned<Stmt> # "statement" @=
            async_before_stmt s:stmt -> { s }
          | c:comptime_stmt -> { Spanned::new(c, _state.user().cut(_span)) }
          | l:let_stmt -> { Spanned::new(l, _state.user().cut(_span)) }
          | i:immutable_stmt -> { Spanned::new(i, _state.user().cut(_span)) }
          | r:return_stmt -> { Spanned::new(r, _state.user().cut(_span)) }
          | t:throw_stmt -> { Spanned::new(t, _state.user().cut(_span)) }
          | w:while_stmt -> { Spanned::new(w, _state.user().cut(_span)) }
          | f:for_stmt -> { Spanned::new(f, _state.user().cut(_span)) }
          | m:emit_stmt -> { Spanned::new(m, _state.user().cut(_span)) }
          | a:assign_stmt -> { Spanned::new(a, _state.user().cut(_span)) }
          | e:expr_stmt -> { Spanned::new(e, _state.user().cut(_span)) }
          | b:break_stmt -> { Spanned::new(b, _state.user().cut(_span)) }
          | c:continue_stmt -> { Spanned::new(c, _state.user().cut(_span)) }

        // **A jump may carry its condition after it**, on its own line
        // ([ADR-276](../../../docs/specification/adr/adr-276.md)):
        // `return 250 if speed > 250`, `throw TooFast(speed) if speed > 250`,
        // `break if done`. It is `if cond { jump }` and nothing else - the
        // tree is that `if`, so every rule of `if` holds.
        //
        // The bare `return if done` is tried first, and only where no block
        // follows the condition: `return if c { a } else { b }` is a `return`
        // of an `if` expression, as it always was (D2).
        rule return_stmt -> Stmt @=
            KW_RETURN cond:exit_guard semi? -> {
                guarded(Stmt::Return(None), cond, _state.user().cut(_span))
            }
          | KW_RETURN value:expr? cond:exit_guard? semi? -> {
                match cond {
                    Some(cond) => guarded(Stmt::Return(value), cond, _state.user().cut(_span)),
                    None => Stmt::Return(value),
                }
            }

        // The condition of a jump, **on the jump's line**: an `if` that begins
        // a line is a statement of its own (D3).
        rule exit_guard -> Expr =
            same_line KW_IF cond:head_expr not("{") -> { cond }

        // Kap 3.3 and [ADR-276](../../../docs/specification/adr/adr-276.md).
        // **No value and no label**, which is why each of these is one keyword
        // and a rule of two lines: `break` in a language whose loops are
        // statements has nothing to carry out (D3), and the label is a second
        // naming scheme for the one case the unlabelled form does not reach
        // (D2).
        //
        // **Last in `stmt`, and that is measured rather than tidy** (D8). The
        // alternation is tried in order, so arms here are reached only by a
        // statement no earlier arm took - which, placed last, means the `}` that
        // ends a block and nothing else. Beside `return_stmt`, where they read
        // best, the two are tried and fail for *every* assignment and every bare
        // expression: **740 instructions a statement** and +1.28% on a
        // statement-dense file, against **665 per block** here, and a program has
        // far fewer blocks than statements (ADR-276 D19).
        //
        // It is free to choose because both words are reserved (ADR-276 D9), so
        // `NAME` cannot take one and no earlier arm can swallow a jump. The
        // ordering costs reading order and is paid back at 740 instructions a
        // statement, which is the whole reason this comment is here: an ordering
        // with no reason attached is one the next person tidies.
        rule break_stmt -> Stmt =
            KW_BREAK semi? -> { Stmt::Break }

        rule continue_stmt -> Stmt =
            KW_CONTINUE semi? -> { Stmt::Continue }

        // **`emit item` hands one item to a `@stream` entry's walk**
        // ([ADR-grammar-typed-read-v2](../../../../docs/specification/adr/adr-grammar-typed-read-v2.md)
        // D7, #2061), in the action of a rule the entry
        // reaches. `emit` is no reserved word, so a call, a field, an index
        // or an assignment of a name `emit` (`emit(x)`, `emit.x`, `emit = 1`)
        // stays what it was: the statement needs a value on the same line,
        // and none of those.
        rule emit_stmt -> Stmt =
            KW_EMIT same_line not("(") not("[") not(".") not("=") not("?") not("{") value:expr semi? -> { Stmt::Emit(value) }

        // Kap 7.1: `throw` is the only way an error originates. Without it a
        // program could propagate what `std` produced and never produce one of
        // its own (ADR-023 D2).
        rule throw_stmt -> Stmt @=
            KW_THROW value:expr cond:exit_guard? semi? -> {
                let jump = Stmt::Expr(Expr::Throw(nikaia_std::block::Boxed::new(value), NodeId::parsed()));
                match cond {
                    Some(cond) => guarded(jump, cond, _state.user().cut(_span)),
                    None => jump,
                }
            }

        rule kw_mut -> () = KW_MUT -> { () }

        // Part II 10.2: `comptime LIMIT = 4 * 1024`, and the same form at item
        // level. **No `mut`**, which is not an omission
        // ([ADR-287](../../../../docs/specification/adr/adr-287.md) D7): a
        // constant is a value rather than a place, so there is nothing for a
        // second assignment to reach.
        rule comptime_stmt -> Stmt =
            KW_COMPTIME
            bounds:comptime_bounds?
            name:NAME
            ty:type_annotation?
            "="
            val:expr
            semi?
            -> {
                Stmt::Comptime { name, ty, value: val, bounds: bounds.unwrap_or_default() }
            }

        // `comptime(steps: 50G, ram: 16Gi)`: the bounds one `comptime` raises,
        // named as a call's options are
        // ([ADR-321](../../../../docs/specification/adr/adr-321.md) D11). Which
        // names there are is the checker's question (`NK1109`).
        rule comptime_bounds -> Vec<ConfigArg> =
            "(" bounds:bare_config_args ")" -> { bounds }

        // Part I 9.2 and [ADR-287](../../../../docs/specification/adr/adr-287.md)
        // D2's other half: the same form where an item stands.
        //
        // **`pub` is Part I 9.2's existing rule for Constants** rather than a
        // new one, which is why the statement form has no such flag and this
        // one does: what `pub` means here is what it means on a `struct`.
        //
        // Written as a rule of its own rather than by giving `comptime_stmt` an
        // optional `pub`, because the two produce different types - a `Stmt`
        // and an `Item` - and one rule handing back either is a rule that says
        // less about where it may stand.
        rule comptime_item -> Item =
            vis:kw_pub?
            KW_COMPTIME
            bounds:comptime_bounds?
            name:NAME
            ty:type_annotation?
            "="
            val:expr
            semi?
            -> {
                Item::Comptime {
                    name,
                    ty,
                    value: val,
                    public: vis.is_some(),
                    bounds: bounds.unwrap_or_default(),
                }
            }

        // **`immutable x = e`, deeply immutable**
        // ([ADR-389](../../../../docs/specification/adr/adr-389.md) D1, D2): a
        // `let` of one name whose value nothing reachable from it ever changes,
        // which is the checker's to hold (`NK1331`). One name and no tuple, as
        // Part I 2.1 writes it. **No `mut`**: the two words promise opposite
        // things, so the pair gets a sentence rather than a parse error at the
        // `mut`.
        rule immutable_stmt -> Stmt =
            KW_IMMUTABLE KW_MUT fail(
                "`immutable mut` doesn't exist: `immutable` promises that nothing \
                 reachable from the value ever changes. Write `let mut` for a binding \
                 that changes."
            ) -> { Stmt::Break }
          | KW_IMMUTABLE
            name:NAME
            ty:type_annotation?
            "="
            val:expr
            semi?
            -> {
                Stmt::Let {
                    names: vec![name],
                    shape: Vec::new(),
                    mutable: false,
                    mut_names: Vec::new(),
                    deep: true,
                    ty,
                    value: val
                }
            }

        // **`immutable X = f()` where an item stands parses, and is refused**
        // (ADR-389 D4): its evaluation on first access is not built yet (#1199,
        // p1199b), and a program that writes it gets that sentence rather than
        // a parse error at the word, nor a binding silently taken for another.
        rule immutable_item -> Item =
            kw_pub? KW_IMMUTABLE fail(
                "An `immutable` where an item stands isn't built yet. Bind it inside \
                 the function that reads it, or write `comptime` for a value known at \
                 build time."
            ) -> { Item::Import { path: Vec::new(), alias: None } }

        rule let_stmt -> Stmt =
            KW_LET
            mutable:kw_mut?
            head:let_names
            ty:type_annotation?
            "="
            val:expr
            semi?
            -> {
                let (names, shape, marks) = head;
                let (mutable, mut_names) = marked_names(mutable.is_some(), marks);
                Stmt::Let {
                    names,
                    shape,
                    mutable,
                    mut_names,
                    deep: false,
                    ty,
                    value: val
                }
            }

        // **One name, or a tuple of names nested as deep as it is written**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md),
        // [ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md)): the same
        // irrefutable pattern as a `for` head - names, `_` and tuples of them.
        // No variant: a variant can fail to match, and that is `match`'s job.
        // A variant written here still parses, as shape `[-1]`, so that the
        // checker refuses it with `NK1259`'s sentence rather than a list of
        // tokens.
        //
        // **`_` is a position of a destructured tuple**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D6), and the
        // single-name form takes it too - and `let _ = f()`
        // ignores a whole value (D7). Two `_` in one list are fine: nothing is bound.
        //
        // **Each name says whether `mut` stood in front of it** (ADR-views-v5
        // D24, section 6, #1133): `let (a, mut b) = …` is `let mut` on `b` alone.
        rule let_names -> (Vec<Symbol>, Vec<i64>, Vec<bool>) =
            v:variant_head -> { v }
          | p:tuple_pattern -> {
                let (names, shape, marks) = p;
                let (names, shape) = flat_shape((names, shape));
                (names, shape, marks.iter().map(Option::is_some).collect())
            }

        // A variant in a head, kept only to be refused (`NK1259`).
        rule variant_head -> (Vec<Symbol>, Vec<i64>, Vec<bool>) =
            NAME path_segment* "(" first:tuple_pattern rest:tuple_pattern_tail* ")" -> {
                let mut names = first.0;
                for (n, _, _) in rest {
                    names.extend(n);
                }
                let marks = vec![false; names.len()];
                (names, vec![-1], marks)
            }

        // Names in written order, the shape in prefix order (a tuple's
        // width, `0` for a name), and for each name the byte a `mut` in front
        // of it stood at. `(p)` is `p`.
        //
        // **`mut` in front of one name** (ADR-views-v5 D24, section 6, #1133)
        // is `let mut` on that name alone in a `let` or a `for`; a lambda's
        // pattern still refuses it (`NK1307`, `closure_param`).
        rule tuple_pattern -> (Vec<Symbol>, Vec<i64>, Vec<Option<usize>>) =
            n:let_name -> { (vec![n], vec![0], vec![None]) }
          | "(" first:tuple_name_part rest:tuple_pattern_tail* ")" -> {
                if rest.is_empty() {
                    first
                } else {
                    let mut names = Vec::new();
                    let mut shape = vec![1 + rest.len() as i64];
                    let mut marks = Vec::new();
                    for (n, sh, m) in std::iter::once(first).chain(rest) {
                        names.extend(n);
                        shape.extend(sh);
                        marks.extend(m);
                    }
                    (names, shape, marks)
                }
            }

        rule mut_name -> usize @=
            KW_MUT -> { _span.start }

        // A part of a tuple, or a name written `mut`.
        rule tuple_name_part -> (Vec<Symbol>, Vec<i64>, Vec<Option<usize>>) =
            p:tuple_pattern -> { p }
          | at:mut_name n:let_name -> { (vec![n], vec![0], vec![Some(at)]) }

        rule tuple_pattern_tail -> (Vec<Symbol>, Vec<i64>, Vec<Option<usize>>) = "," p:tuple_name_part -> { p }

        // The ignore pattern carries the symbol `_`, which is what the emitter
        // writes below and what the checker looks for (`NK1144`). It is a symbol no `NAME` can
        // produce any more, so nothing else in the compiler can mistake a name
        // for it.
        rule let_name -> Symbol =
            n:NAME -> { n }
          | UNDERSCORE -> { _state.intern("_") }

        rule type_annotation -> Type =
            ":" ty:type_ref -> { ty }

        // Kap 3.3. The head is parsed with the brace-free expression grammar:
        // in `for d in whole { ... }` the brace opens the body, never a struct
        // literal - the same restriction Rust puts on this position.
        // Kap 3.3. Before `expr_stmt` in `stmt`, or `while` would be read as an
        // identifier and the condition as a statement of its own - which is
        // exactly what happened before this rule existed: three statements, no
        // error, and `rustc` complaining about a file nobody wrote.
        rule while_stmt -> Stmt =
            KW_WHILE cond:head_expr body:block semi?
            -> {
                Stmt::While { cond, body }
            }

        // **`mut` stands in front of the whole head** (ADR-views-v5 D24), as it
        // stands in front of a `let`'s, and marks every name in it.
        rule for_stmt -> Stmt =
            KW_FOR mutable:kw_mut? head:let_names KW_IN
            iter:head_expr body:block handled:loop_catch? semi?
            -> {
                let (bindings, shape, marks) = head;
                let (mutable, mut_names) = marked_names(mutable.is_some(), marks);
                let (caught, handler, armed) = match handled {
                    Some((caught, handler, armed)) => (caught, Some(handler), armed),
                    None => (None, None, false),
                };
                Stmt::For { bindings, shape, mutable, mut_names, iter, body, handler, caught, armed }
            }

        // **A `catch` at a loop's end handles a failed step**
        // (ADR-loop-failure-v2 D8): `} catch e { … }`, or `} catch { … }`
        // where the error is `error`; a block of arms is `match error { … }`
        // (ADR-catch-1 D1), and each arm says by its error whether the loop
        // reads on.
        rule loop_catch -> (Option<Symbol>, Block, bool) =
            KW_CATCH handler:catch_arms -> { (None, handler, true) }
          | KW_CATCH caught:NAME? handler:block -> { (caught, handler, false) }

        // **A `catch` block whose first item is an arm is a `match` over
        // `error`** (ADR-catch-1 D1): no statement begins with `pattern =>`
        // (D2), so a block of statements falls to the next alternative.
        rule catch_arms -> Block @=
            "{" arms:match_arm+ "}" -> {
                let at = _state.user().cut(_span.clone());
                let value = ast::spanned(Expr::Variable(_state.intern("error"), NodeId::parsed()), at);
                let matched = Expr::Match { value: nikaia_std::block::Boxed::new(value), arms, id: NodeId::parsed() };
                Block { stmts: vec![Spanned::new(Stmt::Expr(ast::spanned(matched, at)), at)] }
            }

        // **A `for` head is a `let`'s pattern** (ADR-patterns-v1): `for (_, bucket) in
        // order`, `for (name, (line, col)) in places`.
        rule ident_tail -> Symbol = "," n:NAME -> { n }

        rule assign_stmt -> Stmt =
            target:target_tuple "=" value:expr semi?
            -> { Stmt::Assign { target, op: None, value } }
          | target:postfix_expr op:assign_op value:expr semi?
            -> { Stmt::Assign { target, op, value } }

        // **A tuple on the left of `=`** (ADR-tuple-assignment-v1 D2): each
        // position is a place, `_` or a tuple of these. The numbering pass
        // writes the assignments out (`tuple_assign.nika`).
        rule target_tuple -> Expr =
            "(" head:target_part tail:target_tail+ ","? ")" -> {
                let mut parts = vec![head];
                parts.extend(tail);
                Expr::Tuple(parts, NodeId::parsed())
            }
          | "(" t:target_tuple ")" -> { t }

        rule target_tail -> Expr = "," p:target_part -> { p }

        rule target_part -> Expr @=
            t:target_tuple -> { t }
          | UNDERSCORE -> { Expr::Variable(_state.intern("_"), NodeId::parsed()) }
          | e:expr -> {
                let at = _state.user().cut(_span.clone());
                let name = _state.intern(&nikaia_compiler::tuple_assign::tuple_part_name(_span.start as i64));
                nikaia_compiler::tuple_assign::tuple_part(name, ast::spanned(e, at))
            }

        // The compound forms first: a bare `=` would take the first character
        // of `+=` and leave an expression that cannot parse.
        rule assign_op -> Option<BinaryOp> =
            "+=" -> { Some(BinaryOp::Add) }
          | "-=" -> { Some(BinaryOp::Sub) }
          | "*=" -> { Some(BinaryOp::Mul) }
          | "/=" -> { Some(BinaryOp::Div) }
          | "%=" -> { Some(BinaryOp::Rem) }
          | "&=" -> { Some(BinaryOp::BitAnd) }
          | "|=" -> { Some(BinaryOp::BitOr) }
          | "^=" -> { Some(BinaryOp::BitXor) }
          | "<<=" -> { Some(BinaryOp::Shl) }
          | ">>=" -> { Some(BinaryOp::Shr) }
          | "=" -> { None }

        // **A statement whose expression is a jump *is* that statement**
        // ([ADR-276](../../../../docs/specification/adr/adr-276.md) D21), and
        // this line is what makes that true rather than nearly true.
        //
        // `break_stmt` and `continue_stmt` are **last** in `stmt`, measured and
        // argued there (740 instructions a statement,
        // [ADR-276](../../../../docs/specification/adr/adr-276.md) D19) — so
        // once D1 put the two words in the expression grammar, `expr_stmt`
        // reached them first and a bare `break` became `Stmt::Expr(Expr::Break(NodeId::parsed()))`.
        // Every analysis that asks about a jump asks about the *statement*, so
        // `NK1133` — *nothing after a `break` in the same block is reached*,
        // which is D3's whole safety net — stopped firing.
        //
        // Normalising in the action costs nothing to parse and hands the rest
        // of the compiler the tree it had. The alternative was two failed
        // keyword matches in front of every expression statement, which is the
        // cost that ordering was chosen to avoid.
        // `break if done` and `continue if skip` are tried here and not in
        // `break_stmt`: `break` is also an expression, so `e:expr` below takes
        // the word and leaves the `if` for a statement of its own
        // ([ADR-276](../../../docs/specification/adr/adr-276.md) D23). Each arm
        // costs a keyword compare, and only on a statement no earlier arm took.
        rule expr_stmt -> Stmt @=
            KW_BREAK cond:exit_guard semi? -> {
                guarded(Stmt::Break, cond, _state.user().cut(_span))
            }
          | KW_CONTINUE cond:exit_guard semi? -> {
                guarded(Stmt::Continue, cond, _state.user().cut(_span))
            }
          | e:expr semi? -> {
                match e {
                    Expr::Break(_) => Stmt::Break,
                    Expr::Continue(_) => Stmt::Continue,
                    Expr::Return(value, _) => Stmt::Return(value.into_inner()),
                    e => Stmt::Expr(e),
                }
            }

        // --- Expressions ---

        pub rule expr -> Expr # "expression" @=
            e:expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule expr_bare -> Expr =
            c:closure_expr -> { c }
          | e:catch_expr -> { e }

        // Kap 7.1: `fs::map(path, fs::Root::Anywhere) catch { … }` - the error is `error` inside.
        rule catch_expr -> Expr @=
            e:catch_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule catch_expr_bare -> Expr =
            value:coalesce_expr handler:catch_tail? -> {
                match handler {
                    Some(handler) => Expr::TryCatch { expr: nikaia_std::block::Boxed::new(value), handler, id: NodeId::parsed() },
                    None => value,
                }
            }

        rule catch_tail -> Block =
            KW_CATCH b:catch_arms -> { b }
          | KW_CATCH b:block -> { b }

        // Kap 3.5: `value ?? fallback`.
        rule coalesce_expr -> Expr @=
            e:coalesce_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule coalesce_expr_bare -> Expr =
            value:range_expr fallback:coalesce_tail? -> {
                match fallback {
                    Some(fallback) => Expr::Coalesce {
                        value: nikaia_std::block::Boxed::new(value),
                        fallback: nikaia_std::block::Boxed::new(fallback), id: NodeId::parsed()
                    },
                    None => value,
                }
            }

        // **Right-associative**, so `a ?? b ?? c` is `a ?? (b ?? c)`
        // ([ADR-278](../../../docs/specification/adr/adr-278.md)). It used to
        // be `or_expr`, which is *below* this rule in the precedence chain and
        // therefore cannot hold a second `??` - so a chain was a parse error
        // naming the second one, in a language whose page says `??` provides a
        // fallback and never says a value may have only one.
        //
        // The direction is what the types ask for: the last fallback is the
        // plain value that ends the chain, and every `??` before it takes the
        // `T?` on its left. Left-associative would work too, since coalescing
        // is associative - and this is the reading every language with the
        // operator has, which is worth more than a coin toss.
        rule coalesce_tail -> Expr =
            "??" e:coalesce_fallback -> { e }
          // **There is no postfix `??`**
          // ([ADR-279](../../../docs/specification/adr/adr-279.md) D3). Without
          // this the reader of [ADR-http-v1](../../../../docs/specification/adr/adr-http-v1.md)
          // D1's own line got *expected one value* and a list of tokens - true,
          // and no help at all to someone who wrote the two characters on
          // purpose. [Part III C.2](../../../docs/specification/30-nikaia-tooling.md)
          // asks for the reason and one concrete way out, and there are three.
          | "??" fail(
                "`??` needs a fallback after it. Write `a ?? b` for a default value, \
                 `a ?? throw NotFound` or `a ?? return r` to leave, or \
                 `a ?? panic(\"...\")` if the value must be there."
            ) e:coalesce_fallback -> { e }

        // **A fallback is one value, or it is bracketed**
        // ([ADR-279](../../../docs/specification/adr/adr-279.md) D1).
        //
        // `??` sits above the whole binary chain, so its fallback used to reach
        // rightwards across every operator there is - and `a ?? 0 > 3` was
        // `a ?? (0 > 3)` while looking like `(a ?? 0) > 3`. That is not a
        // theory: with `a: bool?`, `a ?? x == y` type-checks **both** ways and
        // the two answers differ, measured at `false` against `true`.
        //
        // Taking `unary_expr` rather than `coalesce_expr` is the whole fix: a
        // literal, a name, a call, a field, a `-1` and a bracketed expression
        // are all reachable from there, and no binary operator is. The
        // recursive `coalesce_tail?` keeps `a ?? b ?? c` a chain
        // ([ADR-278](../../../docs/specification/adr/adr-278.md) D15).
        //
        // The `#` label is what keeps the refusal in this language's words:
        // without it the message lists every token that could have followed.
        //
        // **A `-` after the fallback is refused too**: it is the one binary
        // operator that can also begin a statement, so `a ?? 0 - 1` used to be
        // `a ?? 0` and then a statement `-1` that does nothing.
        rule coalesce_fallback -> Expr # "one value, or an expression in brackets" @=
            e:coalesce_fallback_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule coalesce_fallback_bare -> Expr =
            head:unary_expr tail:coalesce_tail? not(subtract_minus) -> {
                match tail {
                    Some(fallback) => Expr::Coalesce {
                        value: nikaia_std::block::Boxed::new(head),
                        fallback: nikaia_std::block::Boxed::new(fallback), id: NodeId::parsed()
                    },
                    None => head,
                }
            }
          | unary_expr coalesce_tail? subtract_minus fail(
                "The fallback after `??` is a single value unless you use brackets. \
                 Put brackets around the part you mean: `(a ?? 0) - 1`, or \
                 `a ?? (0 - 1)`."
            ) e:unary_expr -> { e }

        // Kap 5.2/5.3: a lambda, with its arguments named or implicit.
        rule closure_expr -> Expr =
            KW_FN "(" params:closure_params? ")" body:block
            -> { lambda(&params.unwrap_or_default(), body) }
          // `fn { … }` takes **no arguments**, and used to take however many of
          // `a`, `b`, `c` its body mentioned (ADR-277 withdrew that). A body that
          // reaches for one of the three is now a body naming something nothing
          // declares, which `NK1117` refuses - so the form needs no rule of its
          // own to be refused by.
          | KW_FN body:block -> {
                Expr::Closure { params: Vec::new(), types: Vec::new(), mutable: Vec::new(), body, id: NodeId::parsed() }
            }

        // **A lambda's parameter takes `mut`**
        // ([ADR-281](../../../../docs/specification/adr/adr-281.md) D12):
        // `kasse.update fn(mut v) { v += 100 }` changes `v` in place, and the
        // caller whose value changes is the lock. It is
        // [ADR-views-v5](../../../../docs/specification/adr/adr-views-v5.md) D3's word
        // with its meaning unchanged, one position over.
        rule closure_params -> Vec<LambdaParam> =
            head:closure_param tail:closure_param_tail* -> {
                let mut params = vec![head];
                params.extend(tail);
                params
            }

        // **`_` is a lambda's argument** (ADR-patterns-v1 D6), which is the position
        // [ADR-277](../../../../docs/specification/adr/adr-277.md)'s function
        // types make common: a lambda handed to a callback type of two arguments
        // can ignore one without inventing a name.
        //
        // No `mut` in front of it: there is nothing bound to change.
        //
        // **A tuple pattern is a lambda's argument too**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md)):
        // `pairs.filter(fn((k, v)) { v > 0 })`. The parameter is named
        // `__nikaia_tuple` and the byte it starts at - a name no `NAME` gives
        // anybody, the prefix the kept calls' arguments use - and `lambda`
        // takes it apart first in the body.
        //
        // **A lambda's parameter takes its type** (Part I 5.3, #2950):
        // `fn(x: i64) { … }`, written as a function's parameter is.
        rule closure_param -> LambdaParam @=
            mutable:kw_mut? name:NAME ty:closure_param_type? -> { (mutable.is_some(), name, None, ty) }
          | UNDERSCORE ty:closure_param_type? -> { (false, _state.intern("_"), None, ty) }
          | pattern:tuple_pattern ty:closure_param_type? -> {
                let (names, shape, marks) = pattern;
                if let Some(at) = marks.iter().flatten().next() {
                    _state.user().a_mut_name(*at);
                }
                let hidden = _state.intern(&format!("__nikaia_tuple{}", _span.start));
                (false, hidden, Some((flat_shape((names, shape)), _state.user().cut(_span))), ty)
            }

        rule closure_param_type -> Type = ":" ty:type_ref -> { ty }

        rule closure_param_tail -> LambdaParam = "," p:closure_param -> { p }

        // Kap 3.3. It binds looser than every operator below it, so `0..<n - 1`
        // is a range ending at `n - 2` rather than a range subtracted from -
        // which is the reading a `for` head wants and the only one that is ever
        // useful.
        //
        // **`..=` includes its end and `..<` does not**, and a bare `a..b` is
        // `a..=b` and warned of (`NK1434`,
        // [ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D28, D29),
        // which is one spelling per meaning across the whole language: a `for`,
        // a slice and a pattern read the same two operators the same way.
        // Kotlin and Swift are the precedent and both read `..<` as *up to, not
        // including*.
        rule range_expr -> Expr @=
            e:range_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule range_expr_bare -> Expr =
            start:or_expr end:range_tail? -> {
                match end {
                    Some((inclusive, dots, end)) => Expr::Range {
                        start: nikaia_std::block::Boxed::new(start),
                        end: nikaia_std::block::Boxed::new(end),
                        inclusive, dots, id: NodeId::parsed()
                    },
                    None => start,
                }
            }

        // `..<` and `..=` before the bare `..`: a PEG keeps the first
        // alternative that matches, so `..` would take the two dots of either
        // and leave the third character stranded.
        rule range_tail -> (bool, Option<u32>, Expr) =
            "..<" e:or_expr -> { (false, None, e) }
          | "..=" e:or_expr -> { (true, None, e) }
          | dots:bare_dots e:or_expr -> { (true, Some(dots), e) }

        rule bare_dots -> u32 @= ".." -> { _state.user().cut(_span).start }

        // **Every operator level folds a head and its steps, each step with the
        // byte its right operand ends at** (#5042): the node the fold builds
        // for it spans from the chain's start to there, so the inner node of
        // `a + b + c` is `a + b`, as a postfix step's is (`postfix_expr`).
        rule or_expr -> Expr @=
            e:or_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule or_expr_bare -> Expr @=
            head:and_expr tail:or_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule or_tail -> (BinaryOp, Expr, Span, u32) @= "||" e:and_expr -> { (BinaryOp::Or, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule and_expr -> Expr @=
            e:and_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule and_expr_bare -> Expr @=
            head:cmp_expr tail:and_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule and_tail -> (BinaryOp, Expr, Span, u32) @= "&&" e:cmp_expr -> { (BinaryOp::And, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule cmp_expr -> Expr @=
            e:cmp_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule cmp_expr_bare -> Expr @=
            head:bit_or_expr tail:cmp_tail? -> {
                fold_binary(head, _state.user().cut(_span).start, tail.into_iter().collect::<Vec<_>>())
            }

        rule cmp_tail -> (BinaryOp, Expr, Span, u32) @= op:cmp_op e:bit_or_expr -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        // **The bit operators, below the comparisons and above the sums**
        // ([ADR-285](../../../../docs/specification/adr/adr-285.md) D10): Rust's
        // and Go's order, `|` then `^` then `&` then the shifts. Each one-
        // character operator is kept off its two-character neighbour - `|` off
        // `||` and `|=`, `&` off `&&` and `&=`, `^` off `^=` - so a line that
        // writes the other is read as the other.
        rule bit_or_expr -> Expr @=
            e:bit_or_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule bit_or_expr_bare -> Expr @=
            head:bit_xor_expr tail:bit_or_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule bit_or_tail -> (BinaryOp, Expr, Span, u32) @=
            "|" not("|") not("=") e:bit_xor_expr -> { (BinaryOp::BitOr, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule bit_xor_expr -> Expr @=
            e:bit_xor_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule bit_xor_expr_bare -> Expr @=
            head:bit_and_expr tail:bit_xor_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule bit_xor_tail -> (BinaryOp, Expr, Span, u32) @=
            "^" not("=") e:bit_and_expr -> { (BinaryOp::BitXor, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule bit_and_expr -> Expr @=
            e:bit_and_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule bit_and_expr_bare -> Expr @=
            head:shift_expr tail:bit_and_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule bit_and_tail -> (BinaryOp, Expr, Span, u32) @=
            "&" not("&") not("=") e:shift_expr -> { (BinaryOp::BitAnd, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule shift_expr -> Expr @=
            e:shift_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule shift_expr_bare -> Expr @=
            head:add_expr tail:shift_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule shift_tail -> (BinaryOp, Expr, Span, u32) @= op:shift_op e:add_expr -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule shift_op -> BinaryOp =
            "<<" not("=") -> { BinaryOp::Shl }
          | ">>" not("=") -> { BinaryOp::Shr }

        // `<=` before `<`: the shorter one would win otherwise and leave `=`
        // to be read as an assignment.
        rule cmp_op -> BinaryOp =
            "==" -> { BinaryOp::Eq }
          | "!=" -> { BinaryOp::Ne }
          | "<=" -> { BinaryOp::Le }
          | ">=" -> { BinaryOp::Ge }
          | "<" -> { BinaryOp::Lt }
          | ">" -> { BinaryOp::Gt }

        rule add_expr -> Expr @=
            e:add_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule add_expr_bare -> Expr @=
            head:mul_expr tail:add_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule add_tail -> (BinaryOp, Expr, Span, u32) @= op:add_op e:mul_expr -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule add_op -> BinaryOp =
            "+" -> { BinaryOp::Add }
          | subtract_minus -> { BinaryOp::Sub }

        // ADR-390: a subtraction's `-` is on the line of what it subtracts
        // from; a `-` that begins a line begins what is written there.
        rule subtract_minus -> () = same_line "-" -> { () }

        rule mul_expr -> Expr @=
            e:mul_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule mul_expr_bare -> Expr @=
            head:cast_expr tail:mul_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule mul_tail -> (BinaryOp, Expr, Span, u32) @= op:mul_op e:cast_expr -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule cast_expr -> Expr @=
            e:cast_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule cast_expr_bare -> Expr @=
            head:unary_expr casts:cast_tail* -> { fold_casts(head, _state.user().cut(_span).start, casts) }

        rule cast_tail -> (Type, u32) @=
            KW_AS ty:type_ref -> { (ty, _state.user().cut(_span).end) }

        rule mul_op -> BinaryOp =
            "*" -> { BinaryOp::Mul }
          | "/" -> { BinaryOp::Div }
          | "%" -> { BinaryOp::Rem }

        // Labelled as well as `expr`, and for the operand rather than for the
        // whole: `1 + ` fails inside `add_tail`, whose operand is a
        // `mul_expr`, so the label on `expr` never sees it. Every operand
        // chain bottoms out here at the position the operand should have
        // started.
        rule unary_expr -> Expr # "expression" @=
            e:unary_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule unary_expr_bare -> Expr =
            // **A `-` written against the digits is part of the number**, and
            // it is first because the alternative below would otherwise take
            // it: `-9223372036854775808` is `i64::MIN`, and as a negation of a
            // positive literal its digits do not fit the type it belongs to.
            // Every other number in the range parsed either way, which is why
            // this was one number missing rather than a hole.
            n:negative_number_lit -> { crate::ast::numbered_int_literal(n.0, n.1, NodeId::parsed()) }
          | op:unary_op e:unary_expr -> {
                Expr::Unary { op, expr: nikaia_std::block::Boxed::new(e), id: NodeId::parsed() }
            }
          | e:postfix_expr -> { e }

        rule unary_op -> UnaryOp =
            "-" -> { UnaryOp::Neg }
          | "!" -> { UnaryOp::Not }
          // **`ref x` is a view of `x`**
          // ([ADR-184](../../../../docs/specification/adr/adr-184.md) D1), and
          // `&x` is the spelling it replaces. A bare `ref` with no expression
          // after it is not this arm at all, which is what leaves `ref` an
          // ordinary name.
          | KW_REF -> { UnaryOp::Ref }

        // `@=` for the chain's first byte: each step's node spans from it to
        // the step's end (#1977).
        rule postfix_expr -> Expr @=
            base:primary_expr tail:postfix_tail* -> { fold_postfix(base, _state.user().cut(_span).start, tail) }

        // **A step with the byte it ends at** (#1977): the node the fold
        // builds for it spans from the chain's start to there, so a warning
        // on an inner step stands at that step and its edit can be written.
        rule postfix_tail -> (Postfix, u32) @=
            p:postfix_step -> { (p, _state.user().cut(_span).end) }

        // The trailing-lambda form first (Kap 5.2): `.map fn: a.id` has no
        // parentheses, so the plain method rule would stop before the `fn:` and
        // leave it stranded.
        rule postfix_step -> Postfix =
            // `.route("/x") fn { … }`: arguments *and* a trailing lambda. It
            // has to be tried before the plain call, or the call matches and
            // the lambda is left over - which is the parse error this form did
            // not have a grammar for until ADR-277.
            "." name:SEGMENT args:called lambda:trailing_lambda -> {
                let (mut positional, config) = args;
                positional.push(lambda);
                Postfix::Method(name, positional, config)
            }
          | "." name:SEGMENT lambda:trailing_lambda -> {
                Postfix::Method(name, vec![lambda], Vec::new())
            }
          // **A method call names its type arguments as a call does**
          // (Part I 5, Part III 15.1's `p.cast[U]()`, #3610): the brackets
          // stand on the line of the name and a `(` follows them, so
          // `xs.items[i]` stays a field and an index. Only types: a method's
          // brackets are never an index into a value.
          | "." name:SEGMENT same_line "[" types:type_refs "]" args:called
            lambda:trailing_lambda? -> {
                let (mut positional, config) = args;
                positional.extend(lambda);
                Postfix::TypedMethod(name, types, positional, config)
            }
          // **A path after a member access, `field.ty::kind`**
          // ([ADR-type-kinds-v1](../../../../docs/specification/adr/adr-type-kinds-v1.md) D5): a
          // reflected field's `.ty` is a type, and a type is asked with `::`.
          // One field whose name holds both words, `ty::kind`; the checker
          // takes it where the member is a reflected field's `.ty` and refuses
          // it everywhere else (`NK1181`), so it is never a parse error.
          | "." name:SEGMENT "::" member:SEGMENT not("(") -> {
                let joined = format!("{}::{}", _state.interner.resolve(name), _state.interner.resolve(member));
                Postfix::Field(_state.intern(&joined))
            }
          | "." name:SEGMENT args:called? -> {
                match args {
                    // Kap 5.1's `;` reaches a method call too, and what stands
                    // after it is kept: ADR-grammar-build-time-v1 D12's deferred parameters arrive
                    // exactly here, and dropping them was why a `dsl` statement
                    // could not be given any.
                    Some((args, config)) => Postfix::Method(name, args, config),
                    None => Postfix::Field(name),
                }
            }
          // Part I 3.5: `?.name`. **One literal** rather than `"?" "."`, so the
          // generator cannot insert the implicit whitespace between them -
          // `a ? . b` is not safe navigation, and `a ?? b` is the coalescing
          // operator, which this cannot begin to match.
          //
          // **And onto a method**, in the same three shapes the plain `.` has
          // and for the same reason: Part I 3.5 says `?.` reaches a *member*,
          // and a method is one ([ADR-278](../../../docs/specification/adr/adr-278.md)).
          // Each of these must be tried before the bare-field arm below, or
          // that one matches the name and leaves the `(` to fail as an empty
          // parenthesised expression - which is what a reader used to get.
          | "?." name:SEGMENT args:called lambda:trailing_lambda -> {
                let (mut positional, config) = args;
                positional.push(lambda);
                Postfix::SafeMethod(name, positional, config)
            }
          | "?." name:SEGMENT lambda:trailing_lambda -> {
                Postfix::SafeMethod(name, vec![lambda], Vec::new())
            }
          | "?." name:SEGMENT args:called -> {
                let (args, config) = args;
                Postfix::SafeMethod(name, args, config)
            }
          | "?." name:SEGMENT -> { Postfix::SafeField(name) }
          // **`[` on a line of its own is a list literal and not an index**
          // ([ADR-135](../../../../docs/specification/adr/adr-135.md) D3). An
          // index is written on the line its receiver is on; an index across a
          // line break is a shape nobody writes, and reading it as one costs
          // every reader of every list literal a moment of doubt. Rust and
          // JavaScript both chose the other way and both carry the footgun in
          // their style guides.
          // **A cut with an open end** (Part I 2.6, #527): `[..<b]` and
          // `[..b]` start at `0`, and `[a..]` runs to the end - which the
          // fold writes as `a..<base.len()`, the one form a range has.
          | same_line "[" "..<" end:or_expr "]" -> {
                Postfix::Index(Expr::Range {
                    start: nikaia_std::block::Boxed::new(Expr::LitInt { value: 0, negative: false, id: NodeId::parsed() }),
                    end: nikaia_std::block::Boxed::new(end),
                    inclusive: false, dots: None, id: NodeId::parsed()
                })
            }
          | same_line "[" "..=" end:or_expr "]" -> {
                Postfix::Index(Expr::Range {
                    start: nikaia_std::block::Boxed::new(Expr::LitInt { value: 0, negative: false, id: NodeId::parsed() }),
                    end: nikaia_std::block::Boxed::new(end),
                    inclusive: true, dots: None, id: NodeId::parsed()
                })
            }
          | same_line "[" dots:bare_dots end:or_expr "]" -> {
                Postfix::Index(Expr::Range {
                    start: nikaia_std::block::Boxed::new(Expr::LitInt { value: 0, negative: false, id: NodeId::parsed() }),
                    end: nikaia_std::block::Boxed::new(end),
                    inclusive: true, dots: Some(dots), id: NodeId::parsed()
                })
            }
          | same_line "[" start:or_expr ".." "]" -> {
                Postfix::IndexFrom(start, _state.intern("len"))
            }
          | same_line "[" index:expr "]" -> {
                Postfix::Index(index)
            }
          // `not("?")`: `??` is the null-coalescing operator (Kap 3.5), and a
          // `t.0` - a tuple's parts are numbered, and the number is a field
          // name like any other, so nothing downstream has to know.
          | "." index:digits -> { Postfix::Field(_state.intern(&index)) }
          // `p?.0` - a part of a `(A, B)?`, as a nullable (ADR-364).
          | "?." index:digits -> { Postfix::SafeField(_state.intern(&index)) }
          // **`value with { field: … }`**
          // ([ADR-118](../../../../docs/specification/adr/adr-118.md) D1): a
          // copy of a value with named fields changed. A postfix rather than a
          // binary operator, because D1's left operand is *any expression of a
          // struct type* - a name, a field, a call - which is exactly what
          // stands to the left of a postfix tail, and because it nests: D2's
          // `p with { pos: p.pos with { x: 1 } }` is this rule twice.
          //
          // The braces are the literal's and so is `field_inits`, which is why
          // the shorthand `user with { name }` costs nothing here.
          | t:with_tail -> { t }


        // `@=` for the byte: the checker records the operand's type under it and
        // the emitter reads it back, because Rust's functional update needs a
        // name this node does not carry.
        //
        // **An empty `{ }` parses and the checker refuses it**, with `NK1174`.
        // D1's reason is about meaning — a copy that changes nothing is a line
        // the reader would puzzle over — so it belongs where meaning is read;
        // and a `fail` here put its caret on the line *after* the braces,
        // because the parser had already consumed them and the implicit
        // whitespace behind them.
        rule with_tail -> Postfix @=
            KW_WITH "{" fields:field_inits? "}" -> {
                Postfix::With(fields.unwrap_or_default(), crate::ast::offset(_span.start))
            }

        // The lambda `closure_expr` reads, in the position where it follows
        // the call instead of sitting inside its parentheses. Its arguments are
        // the ones it names (Kap 5.2); a `fn { … }` takes none.
        //
        // `fn(user) { … }` is not a second lambda form - it is the explicit
        // spelling of the one form (Kap 5.2), so both positions have to accept
        // the same thing, and `closure_params` is shared with `closure_expr`
        // rather than written twice.
        //
        // The named arm first, for the reason `closure_expr` puts it first: a
        // PEG keeps the first alternative that matches, and the bare arm matches
        // the `fn` of `fn(user) { … }` and then fails on the `(` with the
        // parameter list already unreachable. The `fn ":"` arm stays last and
        // still wins at a `fn:`, because neither arm above it can match a colon.
        rule trailing_lambda -> Expr @=
            e:trailing_lambda_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule trailing_lambda_bare -> Expr =
            KW_FN "(" params:closure_params? ")" body:block -> {
                lambda(&params.unwrap_or_default(), body)
            }
          | KW_FN body:block -> {
                Expr::Closure { params: Vec::new(), types: Vec::new(), mutable: Vec::new(), body, id: NodeId::parsed() }
            }
            // ADR-277: `fn: expr` was removed, and a form that was in the
            // specification deserves a sentence rather than a parse error at
            // the colon. `fail` beats the alternatives at this position, so
            // this is what a reader gets.
          | KW_FN ":" fail("`fn: …` is no longer supported. Write `fn { … }`: with `fn:`, a \
                           `.method()` after the lambda silently became part of its body.") -> {
                Expr::Closure {
                    params: Vec::new(),
                    types: Vec::new(),
                    mutable: Vec::new(),
                    body: Block { stmts: Vec::new() }, id: NodeId::parsed()
                }
            }

        // Kap 5.1: subjects, then a `;`, then options by name. The separator
        // is the whole protocol - what is before it is data and may be
        // positional, what is after it is configuration and may not.
        //
        // **The options-only list comes first**
        // ([ADR-133](../../../../docs/specification/adr/adr-133.md) D1), and it
        // is decided on the second token: an option is `name:` and nothing else
        // in expression position begins that way, so `f(a, b)` fails it at the
        // `,` that follows `a` and the positional alternative takes it.
        //
        // D3's premise is true **since**
        // [ADR-140](../../../../docs/specification/adr/adr-140.md) D1 and was not
        // before it. What used to stand in the way was the other struct literal,
        // Kap 4.2's `Stats(min: first, max: first)`, which is
        // `execute(target_age: 30)` spelled identically and was tried ahead of
        // every call - so this form was read as a literal for a struct nothing
        // declares. D1 takes that spelling out of the language: `Name { … }` is
        // the literal, and `name(field: value)` is a call with options. Where the
        // name **is** a type, `NK1146` says so and names the brace form, because
        // the parser can no longer be the one to tell them apart and does not
        // need to be.
        // **A call's `(` is on the line of what it calls**
        // ([ADR-317](../../../../docs/specification/adr/adr-317.md), #426), as
        // an index's `[` is (ADR-135 D3): a `(` that begins a line begins
        // what is written there. `return null if open` then `(x, 2)` on the
        // next line read as the call `open(x, 2)`, which nothing in the
        // program looked like.
        rule called -> (Vec<Expr>, Vec<ConfigArg>) =
            same_line args:call_arg_list -> { args }

        rule call_arg_list -> (Vec<Expr>, Vec<ConfigArg>) =
            "(" config:bare_config_args ")" -> { (Vec::new(), config) }
          // **And the leading `;` is refused rather than accepted beside it**
          // (D2), which is the signature half's rule reaching the call now that
          // there is a spelling to send a reader to. The cut is what makes this
          // the message: without it the alternative fails, the rule backtracks,
          // and `config_args`' own `;` would parse the old form silently.
          | "(" ";" => fail(
                "This `;` has nothing before it. The `;` separates the main arguments \
                 from the options, so with only options, leave it out: \
                 `execute(target_age: 30)`."
            ) -> { (Vec::new(), Vec::new()) }
          | "(" args:call_args? config:config_args? ")" -> {
                (args.unwrap_or_default(), config.unwrap_or_default())
            }

        rule bare_config_args -> Vec<ConfigArg> =
            head:config_arg tail:config_arg_tail* ","? -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule call_args -> Vec<Expr> =
            head:call_arg tail:call_arg_tail* ","? -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule call_arg_tail -> Expr = "," e:call_arg -> { e }

        // **A tuple spread, `..t`** (ADR-call-spread-v1 D1): a call of the word
        // `@spread`, which no program can declare. The numbering pass writes
        // the values out where the checker has said how many there are
        // (`spread.nika`).
        rule call_arg -> Expr =
            s:call_spread -> { s }
          | e:expr -> { e }

        rule call_spread -> Expr @=
            ".." e:expr -> {
                ast::spanned(Expr::Call {
                    func: nikaia_std::block::Boxed::new(Expr::Variable(_state.intern("@spread"), NodeId::parsed())),
                    args: vec![e],
                    config: Vec::new(),
                    id: NodeId::parsed(),
                }, _state.user().cut(_span))
            }

        rule call_args_tail -> Expr = "," e:expr -> { e }

        rule config_args -> Vec<ConfigArg> =
            ";" head:config_arg tail:config_arg_tail* ","? -> {
                let mut args = vec![head];
                args.extend(tail);
                args
            }

        rule config_arg_tail -> ConfigArg = "," a:config_arg -> { a }


        rule config_arg -> ConfigArg =
            name:NAME ":" value:expr -> { ConfigArg { name, value } }

        // Keyword-led forms first, then the struct literal, then a plain path:
        // `Reading { .. }` must be tried before `Reading` on its own, because a
        // PEG keeps the first alternative that matches.
        rule primary_expr -> Expr @=
            e:primary_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule primary_expr_bare -> Expr =
            a:async_expr -> { a }
          | d:dsl_block_expr -> { d }
          | d:dsl_from_expr -> { d }
          | i:if_expr -> { i }
          | m:match_expr -> { m }
          // Before `struct_lit` and `path_expr`: a keyword and a braced body,
          // which a PEG keeps the first alternative of, would otherwise be read
          // as a struct literal called `select`
          // ([ADR-292](../../../../docs/specification/adr/adr-292.md) D4).
          | s:select_expr -> { s }
          // Part III 15.1's other half, and it sits here for `select`'s reason
          // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D3): a
          // keyword and a block, which a PEG would otherwise read as a struct
          // literal called `unsafe`. `unsafe` is a reserved word now, so it
          // could not be one - but the ordering is the rule and not the
          // accident.
          | u:unsafe_expr -> { u }
          | s:struct_lit -> { s }
          | b:bool_lit -> { b }
          | n:null_lit -> { n }
          // Before `path_expr`: a PEG keeps the first alternative that matches,
          // and `f"…"` starts with what `NAME` reads as the variable `f`.
          | s:f_str_lit -> { s }
          | p:path_expr -> { p }
          | s:str_lit -> { s }
          | c:char_lit -> { c }
          | f:float_lit -> { f }
          | i:int_lit -> { i }
          | b:block_expr -> { b }
          // **Both parenthesised forms in one alternative**, and it is the
          // alternation's **width** that asks for it: the backend's `alt` takes
          // twenty-two arms, and this rule was at the last one when
          // [ADR-292](../../../../docs/specification/adr/adr-292.md) added
          // `select`. These two are the pair it costs nothing to merge - both
          // begin with a `(`, so the *"also possible here"* list a parse error
          // carries is the same either way. That is not true of two
          // keyword-led forms, which is how this was found: nesting `overlap`
          // and `select` together took the word `overlap` out of six recorded
          // messages.
          | g:parenthesised_expr -> { g }
          | l:list_lit -> { l }
          // **The four jumps, where an expression stands**
          // ([ADR-276](../../../../docs/specification/adr/adr-276.md) D20):
          // `=> throw NotFound`, `?? throw Missing`, `else => return 0`. Their
          // type is never, so they fit every expected type.
          //
          // **Last, and keyword-led**, for the reason `dsl_from_expr` gives
          // three lines down in the head chain: each of the four words is
          // reserved, so no earlier alternative can take one, and an
          // alternative that cannot be taken costs a failed keyword match for
          // every primary in every expression. The statement forms are
          // untouched (D2) — `stmt` tries them first, so a `break` on a line of
          // its own is the statement it always was and `NK1133` still answers
          // about what follows it (D3).
          | j:jump_expr -> { j }
          | w:weight_expr -> { w }

        // **`@likely(c)` and `@unlikely(c)`** ([ADR-370](../../../../docs/specification/adr/adr-370.md)
        // D3, Part I 5.6): a `bool` whose value is `c`'s, read as a call of
        // the name the word is, `@` and all, which no program can declare:
        // every pass after the parser sees an ordinary call of a function
        // `std` describes, and only the emitter writes the weight.
        rule weight_expr -> Expr =
            "@likely" "(" e:expr ")" -> {
                Expr::Call {
                    func: nikaia_std::block::Boxed::new(Expr::Variable(_state.intern("@likely"), NodeId::parsed())),
                    args: vec![e],
                    config: Vec::new(),
                    id: NodeId::parsed(),
                }
            }
          | "@unlikely" "(" e:expr ")" -> {
                Expr::Call {
                    func: nikaia_std::block::Boxed::new(Expr::Variable(_state.intern("@unlikely"), NodeId::parsed())),
                    args: vec![e],
                    config: Vec::new(),
                    id: NodeId::parsed(),
                }
            }

        rule jump_expr -> Expr =
            KW_THROW e:expr -> { Expr::Throw(nikaia_std::block::Boxed::new(e), NodeId::parsed()) }
          | KW_RETURN e:returned? -> { Expr::Return(nikaia_std::block::Boxed::new(e), NodeId::parsed()) }
          | KW_BREAK -> { Expr::Break(NodeId::parsed()) }
          | KW_CONTINUE -> { Expr::Continue(NodeId::parsed()) }

        // **What a `return` inside an expression hands back stands on its
        // line** ([ADR-135](../../../docs/specification/adr/adr-135.md) D3's
        // rule). `let x = y ?? return` at the end of a line, in a function
        // that returns nothing, took the next line's statement as the value
        // it returned - `names.push(…)` became what the `return` handed back,
        // and the push never ran where it was written (found moving `dsl`
        // into Nikaia, #125).
        rule returned -> Expr = same_line e:expr -> { e }

        rule float_lit -> Expr =
            f:FLOAT -> { Expr::LitFloat(f, NodeId::parsed()) }

        // Uppercase, so this is lexical: `1 . 5` is not a number, and neither
        // is `1.0 e5`. The exponent is what a program about physical
        // quantities is written in - `9.54791938424326609e-04` beside a `1.0`
        // is the mass of Jupiter, and spelling it out in zeroes is how a digit
        // gets lost. The text is kept as written and handed to the language
        // below, which spells a float literal the same way.
        //
        // **The exponent is written `e`** ([ADR-322](../../../../docs/specification/adr/adr-322.md));
        // `float_end` refuses `1.5E-4` and `1.5G` where they stand.
        rule FLOAT -> String =
            w:DIGITS "." f:DIGITS e:EXPONENT? float_end -> {
                format!("{w}.{f}{}", e.unwrap_or_default())
            }
          | w:DIGITS e:EXPONENT float_end -> { format!("{w}{e}") }

        rule EXPONENT -> String =
            "e" "-" d:digit1 -> { format!("e-{d}") }
          | "e" "+" d:digit1 -> { format!("e+{d}") }
          | "e" d:digit1 -> { format!("e{d}") }

        // The same set without the two brace-led forms, for the head of an
        // `if` or a `for`, where a `{` is the body.
        //
        // **The chain mirrors the ordinary one level for level**
        // ([ADR-301](../../../../docs/specification/adr/adr-301.md) D4): `??`,
        // range, `||`, `&&`, comparison, `+`, `*`, `as`, unary, postfix,
        // primary. **Every level, with no exception** - the only difference
        // between a head and any other position is in `head_primary`, which
        // drops the forms a `{` begins, and those are reachable through
        // parentheses like anything else (D2).
        //
        // A head that parses a *different language* from the body it introduces
        // is the thing this shape must not become, and it had become exactly
        // that four times over: `&&`, `||`, `??`, `as`, `null` and a tuple were
        // each refused in a position the specification put no restriction on.
        rule head_expr -> Expr @=
            e:head_expr_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        // The head's `catch`, the level above `??` as in a body (#884):
        // `match parse(line) catch { null } { … }`. The handler's `{` follows
        // the keyword, so it is not the body's.
        rule head_expr_bare -> Expr =
            value:head_coalesce handler:catch_tail? -> {
                match handler {
                    Some(handler) => Expr::TryCatch { expr: nikaia_std::block::Boxed::new(value), handler, id: NodeId::parsed() },
                    None => value,
                }
            }

        rule head_coalesce -> Expr @=
            e:head_coalesce_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_coalesce_bare -> Expr =
            value:head_range fallback:head_coalesce_tail? -> {
                match fallback {
                    Some(fallback) => Expr::Coalesce {
                        value: nikaia_std::block::Boxed::new(value),
                        fallback: nikaia_std::block::Boxed::new(fallback), id: NodeId::parsed()
                    },
                    None => value,
                }
            }

        // Right-associative, like `coalesce_tail`
        // ([ADR-278](../../../../docs/specification/adr/adr-278.md) D15).
        // The head's half of [ADR-279](../../../docs/specification/adr/adr-279.md)
        // D1, and it is here because `a_head_parses_what_a_body_parses` caught
        // it: narrowing the body's fallback and not this one would have made a
        // `while a ?? x == y` parse where the same line in a body does not,
        // which is exactly the drift [ADR-298](../../../docs/specification/adr/adr-298.md)
        // put that test there to stop.
        rule head_coalesce_tail -> Expr =
            "??" e:head_coalesce_fallback -> { e }
          // The head's half, for the reason the fallback's narrowing has one:
          // `a_head_parses_what_a_body_parses` would catch the difference.
          | "??" fail(
                "`??` needs a fallback after it. Write `a ?? b` for a default value, \
                 `a ?? throw NotFound` or `a ?? return r` to leave, or \
                 `a ?? panic(\"...\")` if the value must be there."
            ) e:head_coalesce_fallback -> { e }

        rule head_coalesce_fallback -> Expr # "one value, or an expression in brackets" @=
            e:head_coalesce_fallback_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_coalesce_fallback_bare -> Expr =
            head:head_unary tail:head_coalesce_tail? -> {
                match tail {
                    Some(fallback) => Expr::Coalesce {
                        value: nikaia_std::block::Boxed::new(head),
                        fallback: nikaia_std::block::Boxed::new(fallback), id: NodeId::parsed()
                    },
                    None => head,
                }
            }

        rule head_range -> Expr @=
            e:head_range_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_range_bare -> Expr =
            start:head_or end:head_range_tail? -> {
                match end {
                    Some((inclusive, dots, end)) => Expr::Range {
                        start: nikaia_std::block::Boxed::new(start),
                        end: nikaia_std::block::Boxed::new(end),
                        inclusive, dots, id: NodeId::parsed()
                    },
                    None => start,
                }
            }

        // The head chain's copy of `range_tail`, and the same three
        // alternatives in the same order
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D28, D29).
        rule head_range_tail -> (bool, Option<u32>, Expr) =
            "..<" e:head_or -> { (false, None, e) }
          | "..=" e:head_or -> { (true, None, e) }
          | dots:bare_dots e:head_or -> { (true, Some(dots), e) }

        // **Neither connective can begin a block**, which is the whole of why
        // they are safe here: the brace problem is about what may stand
        // *immediately* before the `{`, and after `&&` comes a `head_cmp`,
        // which descends to the same brace-free `head_primary` as everything
        // else in this chain.
        rule head_or -> Expr @=
            e:head_or_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_or_bare -> Expr @=
            head:head_and tail:head_or_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_or_tail -> (BinaryOp, Expr, Span, u32) @= "||" e:head_and -> { (BinaryOp::Or, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_and -> Expr @=
            e:head_and_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_and_bare -> Expr @=
            head:head_cmp tail:head_and_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_and_tail -> (BinaryOp, Expr, Span, u32) @= "&&" e:head_cmp -> { (BinaryOp::And, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_cmp -> Expr @=
            e:head_cmp_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_cmp_bare -> Expr @=
            head:head_bit_or tail:cmp_head_tail? -> {
                fold_binary(head, _state.user().cut(_span).start, tail.into_iter().collect::<Vec<_>>())
            }

        rule cmp_head_tail -> (BinaryOp, Expr, Span, u32) @= op:cmp_op e:head_bit_or -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        // The head's copy of the bit and shift levels, `bit_or_expr` down to
        // `shift_expr`, with the same operators and guards (#939): without
        // them a guard or an `if`/`while` head stopped at `<<` or `&`, and
        // NK1197 could not fire there as it does in a `let`.
        rule head_bit_or -> Expr @=
            e:head_bit_or_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_bit_or_bare -> Expr @=
            head:head_bit_xor tail:head_bit_or_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_bit_or_tail -> (BinaryOp, Expr, Span, u32) @=
            "|" not("|") not("=") e:head_bit_xor -> { (BinaryOp::BitOr, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_bit_xor -> Expr @=
            e:head_bit_xor_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_bit_xor_bare -> Expr @=
            head:head_bit_and tail:head_bit_xor_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_bit_xor_tail -> (BinaryOp, Expr, Span, u32) @=
            "^" not("=") e:head_bit_and -> { (BinaryOp::BitXor, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_bit_and -> Expr @=
            e:head_bit_and_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_bit_and_bare -> Expr @=
            head:head_shift tail:head_bit_and_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_bit_and_tail -> (BinaryOp, Expr, Span, u32) @=
            "&" not("&") not("=") e:head_shift -> { (BinaryOp::BitAnd, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_shift -> Expr @=
            e:head_shift_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_shift_bare -> Expr @=
            head:head_add tail:head_shift_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_shift_tail -> (BinaryOp, Expr, Span, u32) @= op:shift_op e:head_add -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_add -> Expr @=
            e:head_add_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_add_bare -> Expr @=
            head:head_mul tail:head_add_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_add_tail -> (BinaryOp, Expr, Span, u32) @= op:add_op e:head_mul -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        rule head_mul -> Expr @=
            e:head_mul_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_mul_bare -> Expr @=
            head:head_cast tail:head_mul_tail* -> { fold_binary(head, _state.user().cut(_span).start, tail) }

        rule head_mul_tail -> (BinaryOp, Expr, Span, u32) @= op:mul_op e:head_cast -> { (op, e, _state.user().cut(_span.clone()), _state.user().cut(_span).end) }

        // `as` names a type ([ADR-285](../../../../docs/specification/adr/adr-285.md)),
        // and a type is not brace-led either - `i64`, `&str`, `Vec[T]`, `T?`.
        rule head_cast -> Expr @=
            e:head_cast_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_cast_bare -> Expr @=
            head:head_unary casts:cast_tail* -> { fold_casts(head, _state.user().cut(_span).start, casts) }

        rule head_unary -> Expr @=
            e:head_unary_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_unary_bare -> Expr =
            op:unary_op e:head_unary -> {
                Expr::Unary { op, expr: nikaia_std::block::Boxed::new(e), id: NodeId::parsed() }
            }
          | e:head_postfix -> { e }

        rule head_postfix -> Expr @=
            base:head_primary tail:postfix_tail* -> { fold_postfix(base, _state.user().cut(_span).start, tail) }

        // **`primary_expr` minus the forms a `{` begins, and nothing else**
        // ([ADR-301](../../../../docs/specification/adr/adr-301.md) D4). What is
        // absent is absent for that one reason and the list is short enough to
        // give in full: `struct_lit`, `block_expr`, `if_expr`, `match_expr`,
        // a `dsl … { … } eod` and an `async(detached)`, whose lambda is a
        // brace. Each of them is written in a head by putting it in parentheses,
        // which `paren_expr` takes a whole `expr` inside (D2).
        //
        // `dsl_from_expr` is here although its sibling is not: the form it
        // refuses has no brace, and the two are separate rules precisely because
        // one of them is a block and the other is not.
        rule head_primary -> Expr @=
            e:head_primary_bare -> { ast::spanned(e, _state.user().cut(_span)) }

        rule head_primary_bare -> Expr =
            b:bool_lit -> { b }
          // Before `path_expr`, for the reason `primary_expr` gives.
          | s:f_str_lit -> { s }
          | p:path_expr -> { p }
          | s:str_lit -> { s }
          | c:char_lit -> { c }
          | f:float_lit -> { f }
          | i:int_lit -> { i }
          // **After the common ones, and measured there** (D5). `primary_expr`
          // lists `null` beside `false` because they read as a pair; nothing
          // makes that an ordering constraint, since `null` is a reserved word
          // and no other alternative can take one. Third in the list it was one
          // failed match in front of every *name* in every head.
          | n:null_lit -> { n }
          // `(a, b)` before `(a)`, for the reason `primary_expr` gives: a tuple
          // is a parenthesised expression until the comma.
          | t:tuple_expr -> { t }
          | p:paren_expr -> { p }
          | l:list_lit -> { l }
          // **Last, and measured there** (D5). In `primary_expr` this stands
          // near the front because the brace-led forms around it constrain the
          // order; here nothing does - `dsl` is a reserved word, so no other
          // alternative can take one - and at the front it was tried and failed
          // for *every* primary in *every* head, which is a keyword match and
          // its bookkeeping per operand. It also cost the one thing a parse
          // error has: `if { }` answered *"expected one of `!`, `-`, `dsl`,
          // `false`, `true`, identifier"*, leading with the rarest of the six.
          | d:dsl_from_expr -> { d }
          | w:weight_expr -> { w }
          // **The way out, named** (D4; ADR-301 D4): a `match` in a
          // condition or a guard is one of the brace-led forms a head leaves
          // out, and the parentheses are what takes it.
          | KW_MATCH fail(
                "A `match` in a condition or a guard is written in parentheses: \
                 `if (match x { .. }) => ..` or `if (match x { .. }) { .. }`."
            ) e:head_primary_bare -> { e }

        // `(a, b)` before `(a)`: a PEG keeps the first alternative that
        // matches, and a tuple is a parenthesised expression until the comma.
        rule tuple_expr -> Expr =
            "(" head:expr tail:call_args_tail+ ","? ")" -> {
                let mut parts = vec![head];
                parts.extend(tail);
                Expr::Tuple(parts, NodeId::parsed())
            }

        rule paren_expr -> Expr =
            "(" e:expr ")" -> { grouped(e) }

        // A tuple and a grouping, which a reader tells apart by the comma and a
        // PEG tells apart by trying the longer one first.
        rule parenthesised_expr -> Expr =
            t:tuple_expr -> { t }
          | p:paren_expr -> { p }

        // **Part I 2.2's one container, written down**
        // ([ADR-135](../../../../docs/specification/adr/adr-135.md) D1):
        // `[1, 2, 3]`, `[]`, and a trailing comma allowed because a list is
        // what a program grows a line at a time.
        //
        // Nothing else in an expression begins with a `[`, so the position in
        // the alternation is free; it stands beside the other bracketed forms
        // where a reader looks for it.
        //
        // **`@=` because this literal carries its position**
        // ([ADR-152](../../../../docs/specification/adr/adr-152.md) D4): whether
        // it is laid out inline or allocated is its *use*'s answer, the use is
        // the checker's and the lowering is the emitter's, and a statement's
        // byte cannot tell two literals in one statement apart.
        //
        // **`[v; n]`, `n` copies of `v`** ([ADR-362](../../../../docs/specification/adr/adr-362.md)
        // D1): one value, a `;`, one count. Nothing else inside brackets takes
        // a `;`, so `[1, 2; 3]` is refused as a syntax error.
        // The first element is read once, and what follows it says which of
        // the two it is: read twice, a list nested `d` deep would be read
        // `2^d` times.
        rule list_lit -> Expr @=
            "[" head:expr rest:list_rest "]" -> {
                match rest {
                    Ok(count) => Expr::ListRepeat { value: nikaia_std::block::Boxed::new(head), count: nikaia_std::block::Boxed::new(count), id: NodeId::parsed() },
                    Err(tail) => {
                        let mut items = vec![head];
                        items.extend(tail);
                        Expr::ListLit { items, id: NodeId::parsed() }
                    }
                }
            }
          | "[" "]" -> { Expr::ListLit { items: Vec::new(), id: NodeId::parsed() } }

        // `Ok` the count of `[v; n]`, `Err` the elements after the first.
        rule list_rest -> Result<Expr, Vec<Expr>> =
            ";" count:expr -> { Ok(count) }
          | tail:call_args_tail* ","? -> { Err(tail) }

        // **Part I 8.1.2: `async`, the prefix that starts a task**
        // ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md)
        // D5, D6, D7, D8, D9, D10, D11, D12, D13, D14, D15, D22). `async(detached) fn { … }` is a free task (D13),
        // so it parses into `Expr::Spawn`, and a lambda that names an argument
        // meets `NK2103` there. `async e` (`async fn { … }` its lambda form,
        // and the statement `expr_stmt` reads) is `Expr::Async`, `async { … }`
        // `Expr::AsyncGroup`: the checker computes their wait points and groups
        // (#986). A `catch` written directly after the value form or after
        // `async(detached) fn { … }` is its fallback (D22): it parses as the
        // `Expr::TryCatch` around the form, which the checker and the
        // lowering read as the fallback. `async(handle) fn { … }` is `Expr::Spawn`
        // with `child` set (D11): the checker binds it to its group. `within: d`
        // (D16) is the deadline each of the three forms carries. `deferred`
        // (D12) sets `deferred` beside either: alone it is a child handle,
        // with `detached`, in either order, a free one. A misplaced
        // `deferred` is refused here, by name - the way `immutable_item`
        // refuses (ADR-389 D4): a reader gets the sentence, not a parse error
        // at the word. A `catch` after `async { … }` is an ordinary `catch` on
        // the group, a block expression (D9, D22 step 4): the group is no
        // task, so it is never the value form's fallback (#990).
        //
        // The parse error that is reported is the one that reached furthest,
        // so each `fail` stands where the form shows, and no earlier than where
        // another arm stops: on what follows `async`, or on the option it names.
        // A list of several options not built yet names the first. The task of
        // `async e` is a unary operand, so `async a() + async b()` is two tasks.
        rule async_expr -> Expr =
            KW_ASYNC "(" h:async_task_head* OPT_DETACHED "," m:async_task_head* OPT_DEFERRED t:async_task_tail* ")" body:trailing_lambda -> {
                let [within, admission] = async_task_options(h.into_iter().chain(m).collect(), t);
                Expr::Spawn { body: nikaia_std::block::Boxed::new(body), written_async: true, child: false, deferred: true, within: nikaia_std::block::Boxed::new(within), admission: nikaia_std::block::Boxed::new(admission), id: NodeId::parsed() }
            }
          | KW_ASYNC "(" h:async_task_head* OPT_DEFERRED "," m:async_task_head* OPT_DETACHED t:async_task_tail* ")" body:trailing_lambda -> {
                let [within, admission] = async_task_options(h.into_iter().chain(m).collect(), t);
                Expr::Spawn { body: nikaia_std::block::Boxed::new(body), written_async: true, child: false, deferred: true, within: nikaia_std::block::Boxed::new(within), admission: nikaia_std::block::Boxed::new(admission), id: NodeId::parsed() }
            }
          | KW_ASYNC "(" h:async_task_head* OPT_DEFERRED t:async_task_tail* ")" body:trailing_lambda -> {
                let [within, admission] = async_task_options(h, t);
                Expr::Spawn { body: nikaia_std::block::Boxed::new(body), written_async: true, child: true, deferred: true, within: nikaia_std::block::Boxed::new(within), admission: nikaia_std::block::Boxed::new(admission), id: NodeId::parsed() }
            }
          | KW_ASYNC "(" h:async_task_head* OPT_DETACHED t:async_task_tail* ")" body:trailing_lambda -> {
                let [within, admission] = async_task_options(h, t);
                Expr::Spawn { body: nikaia_std::block::Boxed::new(body), written_async: true, child: false, deferred: false, within: nikaia_std::block::Boxed::new(within), admission: nikaia_std::block::Boxed::new(admission), id: NodeId::parsed() }
            }
          | KW_ASYNC "(" h:async_task_head* OPT_HANDLE t:async_task_tail* ")" body:trailing_lambda -> {
                let [within, admission] = async_task_options(h, t);
                Expr::Spawn { body: nikaia_std::block::Boxed::new(body), written_async: true, child: true, deferred: false, within: nikaia_std::block::Boxed::new(within), admission: nikaia_std::block::Boxed::new(admission), id: NodeId::parsed() }
            }
          | KW_ASYNC "(" h:async_race_head* race:async_race_word t:async_race_tail* ")" peek("{") b:block -> {
                let mut options: [Option<Expr>; 2] = [None, None];
                for (which, value) in h.into_iter().chain(t) {
                    options[which] = Some(value);
                }
                let [within, limit] = options;
                Expr::Select(race_arms(b), NodeId::parsed(), nikaia_std::block::Boxed::new(race), nikaia_std::block::Boxed::new(within), nikaia_std::block::Boxed::new(limit), true)
            }
          | KW_ASYNC "(" head:async_group_option tail:async_group_option_tail* ")" peek("{") b:block -> {
                let mut options: [Option<Expr>; 3] = [None, None, None];
                for (which, value) in std::iter::once(head).chain(tail) {
                    options[which] = Some(value);
                }
                let [within, limit, admission] = options;
                Expr::AsyncGroup(b, NodeId::parsed(), nikaia_std::block::Boxed::new(within), nikaia_std::block::Boxed::new(limit), nikaia_std::block::Boxed::new(admission))
            }
          | KW_ASYNC "(" async_built_options l:async_one_task_limit -> { l }
          | KW_ASYNC "(" head:async_one_option t:async_one_tail* ")" not(KW_FN) not(KW_LET) not(KW_FOR) not(KW_WHILE) not("(") not("{") e:unary_expr -> {
                let [within, admission, on] = async_one_options(vec![head], t);
                Expr::Async(nikaia_std::block::Boxed::new(e), NodeId::parsed(), nikaia_std::block::Boxed::new(within), nikaia_std::block::Boxed::new(admission), nikaia_std::block::Boxed::new(on))
            }
          | KW_ASYNC "(" head:async_one_option t:async_one_tail* ")" peek(KW_FN) l:trailing_lambda -> {
                let [within, admission, on] = async_one_options(vec![head], t);
                Expr::Async(nikaia_std::block::Boxed::new(l), NodeId::parsed(), nikaia_std::block::Boxed::new(within), nikaia_std::block::Boxed::new(admission), nikaia_std::block::Boxed::new(on))
            }
            // **`async(on: s) { … }` starts one task on the stepper `s`**
            // (ADR-steps-v1 D1): the block is the task's body, as `fn { … }`
            // would be. Without `on:` the options are a group's, read above.
          | KW_ASYNC "(" head:async_one_option t:async_one_tail* ")" peek("{") l:async_block_task -> {
                let [within, admission, on] = async_one_options(vec![head], t);
                Expr::Async(nikaia_std::block::Boxed::new(l), NodeId::parsed(), nikaia_std::block::Boxed::new(within), nikaia_std::block::Boxed::new(admission), nikaia_std::block::Boxed::new(on))
            }
          | KW_ASYNC "(" OPT_HANDLE ")" fail(
                "`async(handle)` takes a lambda. Write `async(handle) fn { … }`."
            ) -> { Expr::ListLit { items: Vec::new(), id: NodeId::parsed() } }
          | KW_ASYNC "(" async_built_options u:async_unbuilt_option -> { u }
          | KW_ASYNC "(" OPT_DETACHED ")" fail(
                "`async(detached)` takes a lambda. Write `async(detached) fn { … }`."
            ) -> { Expr::ListLit { items: Vec::new(), id: NodeId::parsed() } }
          | KW_ASYNC "(" async_built_options fail(
                "An `async` option is `handle`, `deferred`, `detached`, `race`, `limit:`, `within:`, \
                 `admission:` or `on:`."
            ) -> { Expr::ListLit { items: Vec::new(), id: NodeId::parsed() } }
          | KW_ASYNC peek("{") b:block -> {
                Expr::AsyncGroup(b, NodeId::parsed(), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None))
            }
          | KW_ASYNC not(KW_FN) not(KW_LET) not(KW_FOR) not(KW_WHILE) not("(") e:unary_expr -> {
                Expr::Async(nikaia_std::block::Boxed::new(e), NodeId::parsed(), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None))
            }
          | KW_ASYNC peek(KW_FN) not(async_named_fn) l:trailing_lambda -> {
                Expr::Async(nikaia_std::block::Boxed::new(l), NodeId::parsed(), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None))
            }

        // The block of `async(on: s) { … }` as the lambda `fn { … }` would be,
        // standing where the block does.
        rule async_block_task -> Expr @=
            body:block -> {
                let task = Expr::Closure { params: Vec::new(), types: Vec::new(), mutable: Vec::new(), body, id: NodeId::parsed() };
                ast::spanned(task, _state.user().cut(_span))
            }

        // `async` before a function's declaration is `NK2115` (D5,
        // `async_before_fn`), not a lambda.
        rule async_named_fn = KW_FN NAME -> { () }

        // `async` before a `let` or a loop is read and refused (`NK2115`, D5),
        // as `async_before_fn` is: `parse_unrefined` says it once the parse is
        // through. `async` is a prefix of an expression, and no loop has a
        // value (D30).
        rule async_before_stmt -> () @=
            KW_ASYNC peek(KW_LET) -> { _state.user().a_misplaced_async(_span.start, "let") }
          | KW_ASYNC peek(KW_FOR) -> { _state.user().a_misplaced_async(_span.start, "for") }
          | KW_ASYNC peek(KW_WHILE) -> { _state.user().a_misplaced_async(_span.start, "while") }

        // The options after `async(` up to the first one not built yet, which
        // `async_unbuilt_option` names: of the built ones only `detached` stands
        // before it, so the scan stops there and its `fail` is the furthest any
        // arm of `async_expr` reaches.
        rule async_built_options = ((OPT_DETACHED | OPT_HANDLE | async_task_option_read) ",")* -> { () }
        rule async_task_option_read = async_one_option -> { () }

        // **The options of a form that starts one task** (ADR-async-v7 D15,
        // D16, D18): `within: d` (0) and `admission: s` (1), in any order,
        // before or after `detached` / `handle`, in the one list of options;
        // a later one of the same name wins.
        rule async_task_option -> (usize, Expr) =
            OPT_WITHIN ":" d:expr -> { (0, d) }
          | OPT_ADMISSION ":" s:expr -> { (1, s) }
        rule async_task_head -> (usize, Expr) = o:async_task_option "," -> { o }
        rule async_task_tail -> (usize, Expr) = "," o:async_task_option -> { o }

        // **The options of `async e` that starts one task and joins it at the
        // group's end** (ADR-async-v7 D15; ADR-steps-v1 D1): those of
        // `async_task_option` and `on: s` (2), the stepper it runs on.
        rule async_one_option -> (usize, Expr) =
            o:async_task_option -> { o }
          | OPT_ON ":" s:expr -> { (2, s) }
        rule async_one_tail -> (usize, Expr) = "," o:async_one_option -> { o }

        // **The options of `async { … }`** (ADR-async-v7 D15, D16, D18), in any
        // order: `within:` (0), `limit:` (1), `admission:` (2); a later one of
        // the same name wins.
        rule async_group_option -> (usize, Expr) =
            OPT_WITHIN ":" d:expr -> { (0, d) }
          | OPT_LIMIT ":" d:expr -> { (1, d) }
          | OPT_ADMISSION ":" d:expr -> { (2, d) }
        rule async_group_option_tail -> (usize, Expr) = "," o:async_group_option -> { o }

        // **The options of `async(race) { … }`** (ADR-async-v7 D44): `race`,
        // alone or `race: p` with its policy, and beside it, in any order,
        // `within:` (0) and `limit:` (1) of the group (D15, D16).
        rule async_race_word -> Option<Expr> =
            OPT_RACE ":" p:expr -> { Some(p) }
          | OPT_RACE -> { None }
        rule async_race_option -> (usize, Expr) =
            OPT_WITHIN ":" d:expr -> { (0, d) }
          | OPT_LIMIT ":" d:expr -> { (1, d) }
        rule async_race_head -> (usize, Expr) = o:async_race_option "," -> { o }
        rule async_race_tail -> (usize, Expr) = "," o:async_race_option -> { o }

        // **`limit:` on a form that starts one task** (`NK2112`, D15): read
        // whole, the value form or a handle form, and refused once the parse
        // is through, as `async_before_stmt` is.
        rule async_one_task_limit -> Expr @=
            OPT_LIMIT ":" expr async_group_option_tail* ")" not("{") e:async_one_task_body -> {
                _state.user().a_one_task_limit(_span.start);
                e
            }
        rule async_one_task_body -> Expr = l:trailing_lambda -> { l } | e:unary_expr -> { e }

        rule async_unbuilt_option -> Expr =
            peek(OPT_DEFERRED) fail(
                "`deferred` takes a lambda and implies `handle`, beside `detached` and the task's \
                 options. Write `async(deferred) fn { … }` or `async(detached, deferred) fn { … }`."
            ) -> { Expr::ListLit { items: Vec::new(), id: NodeId::parsed() } }

        rule OPT_HANDLE = "handle" not(ident)
        rule OPT_DEFERRED = "deferred" not(ident)
        rule OPT_DETACHED = "detached" not(ident)
        rule OPT_LIMIT = "limit" not(ident)
        rule OPT_WITHIN = "within" not(ident)
        rule OPT_RACE = "race" not(ident)
        rule OPT_ADMISSION = "admission" not(ident)
        rule OPT_ON = "on" not(ident)

        // Part II, 10.2: a named grammar run over an input, which is a call now
        // Part II, 10.5: a DSL block ends with `} eod`, and the end cannot be
        // found by counting braces - the body is foreign syntax where a `}` may
        // be a string character or absent entirely. So the body is what lies
        // before the marker, taken verbatim; what it *means* is the target
        // grammar's business and is decided when it is lowered.
        // **A grammar from a package is `package::Grammar`**
        // ([ADR-database-v2](../../../../docs/specification/adr/adr-database-v2.md) D20); one the
        // program declares is bare. A name after the grammar's is the entry
        // the block runs (D21); `A::B` is read as `package::Grammar` here, and
        // the checker, which knows the grammars, tells `Grammar::entry` from it.
        rule dsl_block_expr -> Expr =
            KW_DSL first:NAME second:dsl_segment? third:dsl_segment?
            "{" body:until("} eod") "} eod" -> {
                let (package, target) = match second {
                    Some(grammar) => (Some(first), grammar),
                    None => (None, first),
                };
                Expr::Dsl {
                    target,
                    package,
                    entry: third,
                    context: None,
                    content: body.to_text(),
                    id: NodeId::parsed(),
                }
            }

        rule dsl_segment -> Symbol = "::" name:NAME -> { name }

        // **The form that is gone** ([ADR-grammar-syntax-v1](../../../docs/specification/adr/adr-grammar-syntax-v1.md)
        // D5). A grammar is entered by an ordinary call — `Json::value(input)`,
        // through a path since ADR-140 D3, the dot being `NK1147` — and every
        // `entry` rule is an entry (D6), which is what took the silent choice
        // away: the emitter used to pick the *first* `entry` rule, a `par_fold`
        // one beating an earlier one.
        //
        // `fail` beats the alternatives at this position, the shape ADR-277
        // gave `fn:`: a form the specification taught deserves a sentence
        // rather than a parse error at whatever token happens to be next.
        rule dsl_from_expr -> Expr =
            KW_DSL name:NAME KW_FROM fail("`dsl X from e` is no longer supported. Write \
                                           `X::rule(e)`, naming the rule you want to \
                                           start from.") -> {
                Expr::Variable(name, NodeId::parsed())
            }

        // Kap 3.4. The value is a `head_expr` for the reason `if`'s condition is
        // one: `match value {` would otherwise read `value { … }` as a struct
        // literal and take the arms for fields.
        rule match_expr -> Expr =
            KW_MATCH value:head_expr "{" arms:match_arm+ "}" -> {
                Expr::Match { value: nikaia_std::block::Boxed::new(value), arms, id: NodeId::parsed() }
            }

        // **The guard is `if` and it stands on the arm**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D11): the
        // pattern says which values reach the arm and the guard says which of
        // those it takes, so an or-pattern has one guard rather than one per
        // alternative.
        //
        // `head_expr` and not `expr`, for `if`'s own reason one construct over:
        // what follows the condition is `=>` here rather than a `{`, but a
        // struct literal in the guard would still swallow the arm's body if the
        // body is a block, and the head chain is where that is already decided.
        rule match_arm -> MatchArm =
            pattern:match_pattern guard:match_guard? "=>" body:match_arm_body ","? -> {
                MatchArm { pattern, guard, body }
            }

        rule match_guard -> Expr = KW_IF e:head_expr -> { e }

        // **A block body carries where it was read**, as an `expr` body does
        // ([ADR-383](../../../../docs/specification/adr/adr-383.md) D4): the
        // arm has no span of its own, so this is the line `--constructs`
        // gives its pattern (#3666).
        rule match_arm_body -> Expr @=
            b:block -> { ast::spanned(Expr::Block(b, NodeId::parsed()), _state.user().cut(_span)) }
          | a:assigned_arm -> { a }
          | e:expr -> { e }

        // **An arm's body may be an assignment** (Part I 6.4's loop `catch`,
        // `io::IoError::NotText(t) => bad += 1`): a block of that one
        // statement, as `=> { bad += 1 }` is.
        rule assigned_arm -> Expr @=
            a:assign_stmt -> {
                Expr::Block(Block { stmts: vec![Spanned::new(a, _state.user().cut(_span))] }, NodeId::parsed())
            }

        // **The catch-all arm is `else`**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D16), and a
        // bare `_` there is refused with the replacement in the message. The
        // last arm is *everything else*, which is what `else` means one
        // construct over and what `_` does not:
        // [ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) is careful
        // that `_` means **ignore a value that arrived**, and nothing arrives
        // here.
        //
        // Refused in the parser because this is where the two spellings meet,
        // and `only where no name follows it` is still the `UNDERSCORE` rule's
        // own condition - `_name` is a name and reaches the alternative below.
        // **An or-pattern is the outermost shape**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D10), so it
        // is this rule and the one below is *one* alternative. `(0, y) | (y, 0)`
        // is one arm; a `|` inside a tuple's parts is the same rule one level
        // down, because a part is a whole pattern.
        rule match_pattern -> MatchPattern =
            head:match_alternative tail:match_or_tail+ -> {
                let mut all = vec![head];
                all.extend(tail);
                MatchPattern::Or(all)
            }
          | p:match_alternative -> { p }

        rule match_or_tail -> MatchPattern = "|" p:match_alternative -> { p }

        rule pattern_range_tail -> (bool, Option<u32>, Expr) =
            "..<" e:pattern_lit -> { (false, None, e) }
          | "..=" e:pattern_lit -> { (true, None, e) }
          | dots:bare_dots e:pattern_lit -> { (true, Some(dots), e) }

        rule match_alternative -> MatchPattern =
            KW_ELSE -> { MatchPattern::Otherwise }
          | UNDERSCORE fail(
                "The catch-all arm of a `match` is written `else`. Write \
                 `else => \"other\"`: `_` ignores a part of a value, like a tuple \
                 element, and isn't used for the whole arm."
            ) -> { MatchPattern::Otherwise }
          // **A range before a bare literal**, or the literal takes the start
          // and leaves the two dots stranded (ADR-patterns-v1 D28).
          | start:pattern_lit end:pattern_range_tail -> {
                let (inclusive, dots, end) = end;
                MatchPattern::Range { start, end, inclusive, dots }
            }
          // **`null` is a pattern over a `T?`**
          // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D37): the
          // arm taken where the value is not set. A literal node, so every walk
          // that reads a literal reads this one, and the checker says where it
          // may stand.
          | KW_NULL -> { MatchPattern::Literal(Expr::LitNull(NodeId::parsed())) }
          | l:pattern_lit -> { MatchPattern::Literal(l) }
          // **A list pattern** (ADR-patterns-v1 D42): `[]`, `[x]`, `[a, .., z]`,
          // `[h, ..rest]`. Before a literal, so `[` is never read as one. A
          // second `..` parses and is refused by the checker with `NK1258`.
          | "[" "]" -> { MatchPattern::List(Vec::new()) }
          | "[" head:list_part tail:list_part_tail* ","? "]" -> {
                let mut parts = vec![head];
                parts.extend(tail);
                MatchPattern::List(parts)
            }
          // **A bare tuple**, which names no type: `(0, 0)`.
          | "(" parts:match_part_list ")" -> {
                MatchPattern::Tuple { path: Vec::new(), args: None, parts }
            }
          | head:pattern_head "(" parts:match_part_list ")" -> {
                let (path, args) = head;
                MatchPattern::Tuple { path, args, parts }
            }
          // A trailing comma, as `fmt` writes a pattern broken over lines.
          | head:pattern_head "{" fields:pattern_fields rest:named_rest? ","? "}" -> {
                let (path, args) = head;
                MatchPattern::Named { path, args, fields, rest: rest.is_some() }
            }
          // `Point { .. }` - every field, none of them named.
          | head:pattern_head "{" ".." "}" -> {
                let (path, args) = head;
                MatchPattern::Named { path, args, fields: Vec::new(), rest: true }
            }
          | head:pattern_head -> {
                let (path, args) = head;
                MatchPattern::Path(path, args)
            }

        // **A field takes a pattern** (ADR-patterns-v1 D25): `x: px`, `x: 0`,
        // `center: Point { x, .. }`; a field alone is `field: field`.
        rule pattern_fields -> Vec<PatternField> =
            head:pattern_field tail:pattern_field_tail* -> {
                let mut fields = vec![head];
                fields.extend(tail);
                fields
            }

        rule pattern_field_tail -> PatternField = "," f:pattern_field -> { f }

        rule pattern_field -> PatternField =
            name:NAME ":" pat:match_part -> { PatternField { name, pat } }
          | name:NAME -> { PatternField { name, pat: MatchPattern::Path(vec![name], None) } }

        // `, ..` - the fields this pattern does not name (D1).
        rule named_rest = "," ".."

        // **A part is a whole pattern**, which is what makes a pattern nest:
        // `Event::Click(Point { x, .. })` is a tuple whose one part is a named
        // pattern ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D10).
        rule match_part_list -> Vec<MatchPattern> =
            head:tuple_part tail:match_part_tail* ","? -> {
                let mut parts = vec![head];
                parts.extend(tail);
                parts
            }

        rule match_part_tail -> MatchPattern = "," p:tuple_part -> { p }

        rule list_part_tail -> MatchPattern = "," p:list_part -> { p }

        // `..rest` names the remaining elements (ADR-patterns-v1 D43); only a list has
        // a named rest.
        rule list_part -> MatchPattern =
            ".." name:NAME -> { MatchPattern::RestNamed(name) }
          | p:tuple_part -> { p }

        // **`..` is the rest of a variant's or a tuple's values** (ADR-patterns-v1 D35,
        // ADR-patterns-v1 D44): `E::V(..)`, `E::V(a, ..)`, `(.., z)`.
        rule tuple_part -> MatchPattern =
            ".." -> { MatchPattern::Rest }
          | p:match_part -> { p }

        // **`_` is the ignore pattern inside a pattern**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D17): a
        // part is a value that arrived, which is what `_` ignores - `(0, _)`,
        // `Shape::Circle(_)`. It was refused with the catch-all arm's message,
        // which itself says `_` is for a tuple position.
        rule match_part -> MatchPattern =
            UNDERSCORE -> { MatchPattern::Otherwise }
          | p:match_pattern -> { p }

        // --- Keywords ---
        //
        // **A word keyword must not match the beginning of a longer word.** This
        // grammar is scannerless (ADR-001 D2): there is no lexer deciding where a
        // word ends, so a bare `"as"` matched the first two characters of
        // `assert` and left `sert` behind as a type name. Measured, and all of it
        // silent:
        //
        //     true asfoo     ->  `true as foo`
        //     returnx        ->  `return x`
        //     assert c       ->  `let c = true as sert; c;`
        //     forx in 0..=3   ->  `for x in 0..=3`
        //
        // The last one is the shape that matters most: it is a **valid program
        // with a different meaning**, because it binds `x` where the source says
        // `forx`. The others end as `rustc` errors about a name nobody wrote,
        // which is the Part III C.1 class. Either way the source said one thing
        // and the compiler read another.
        //
        // `not(ident)` is the boundary, and it is the whole fix: it consumes
        // nothing and demands that what follows the word cannot continue it. One
        // rule per keyword because the generator has no parameters - and
        // UPPERCASE, which is not a style choice: a lowercase rule is syntactic,
        // so the generator would insert the implicit whitespace *between* the
        // word and the boundary, and `as i32` would then be refused for having a
        // space in it.
        //
        // A digit and an underscore continue a word too (`as2`, `as_of`), and the
        // backend's `ident` accepts both, so they are covered by the same line.
        rule KW_AS = "as" not(ident)
        rule KW_ASYNC = "async" not(ident)
        rule KW_BOUNDARY = "boundary" not(ident)
        rule KW_ENTRY = "entry" not(ident)
        rule KW_BREAK = "break" not(ident)
        rule KW_CATCH = "catch" not(ident)
        rule KW_COMPTIME = "comptime" not(ident)
        rule KW_TEST = "test" not(ident)
        rule KW_CONTINUE = "continue" not(ident)
        rule KW_DSL = "dsl" not(ident)
        rule KW_ELSE = "else" not(ident)
        rule KW_EMIT = "emit" not(ident)
        rule KW_ENUM = "enum" not(ident)
        rule KW_EXTERN = "extern" not(ident)
        rule KW_FALSE = "false" not(ident)
        rule KW_FN = "fn" not(ident)
        rule KW_FOLD = "fold" not(ident)
        rule KW_FOR = "for" not(ident)
        // **Not in `RESERVED`** ([ADR-310](../../../../docs/specification/adr/adr-310.md)
        // D1): `from` is an ordinary name, and this rule exists only so the
        // removed `dsl X from e` still gets its sentence rather than a parse
        // error at whatever token happens to be next. A token matcher and a
        // reserved word are two different things, and this is the first.
        rule KW_FROM = "from" not(ident)
        rule KW_GRAMMAR = "grammar" not(ident)
        rule KW_IF = "if" not(ident)
        rule KW_IMMUTABLE = "immutable" not(ident)
        rule KW_IMPL = "impl" not(ident)
        rule KW_IN = "in" not(ident)
        rule KW_LET = "let" not(ident)
        rule KW_MAIN = "main" not(ident)
        rule KW_MATCH = "match" not(ident)
        rule KW_MUT = "mut" not(ident)
        rule KW_NULL = "null" not(ident)
        rule KW_PAR_FOLD = "par_fold" not(ident)
        rule KW_PUB = "pub" not(ident)
        rule KW_RETURN = "return" not(ident)
        rule KW_RULE = "rule" not(ident)
        rule KW_SELECT = "select" not(ident)
        rule KW_SELF = "self" not(ident)
        rule KW_STRUCT = "struct" not(ident)
        rule KW_SYNC = "sync" not(ident)
        rule KW_THROW = "throw" not(ident)
        rule KW_THROWS = "throws" not(ident)
        rule KW_TRAIT = "trait" not(ident)
        rule KW_TRUE = "true" not(ident)
        rule KW_UNCHECKED = "unchecked" not(ident)
        rule KW_UNSAFE = "unsafe" not(ident)

        // **`ref X` is a view of an `X`**
        // ([ADR-184](../../../../docs/specification/adr/adr-184.md) D1), which
        // is the word this language writes where the one below writes `&`.
        //
        // **In `RESERVED`, and the corpus is not what decided it.** Counting
        // `ref` over every `.nika` file gave **zero** uses, which says the word
        // is free — and it is not: a call written `ref(x)` is a borrow of `(x)`
        // to this grammar and a call to a function named `ref` to its author,
        // and the two are the same characters. A word that is a name in one
        // position and an operator in the next is worse than a reserved one,
        // because the reading nobody meant is the **silent** one
        // ([ADR-010](../../../../docs/specification/adr/adr-010.md) D1's
        // polarity). `crates/nikaia/tests/reserved_below.rs` is what found it,
        // by writing the word in every position a name may stand.
        rule KW_REF = "ref" not(ident)
        // Not reserved (ADR-views-v5 D13): only the mark before a parameter or
        // `self` in a parameter list.
        rule KW_KEEP = "keep" not(ident)

        // The four words of `opaque type T released by f`
        // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D7). They
        // are **not** in `RESERVED`: each is a name everywhere else, and this
        // position is the only one that asks for it.
        rule KW_OPAQUE = "opaque" not(ident)
        rule KW_TYPE = "type" not(ident)
        rule KW_RELEASED = "released" not(ident)
        rule KW_BY = "by" not(ident)
        // `of h` and `len n` after an `extern` declaration's result
        // (ADR-c-boundary-v2 D15, D19): not reserved, as the four above.
        rule KW_OF = "of" not(ident)
        rule KW_LEN = "len" not(ident)
        // `grown by g` after an `extern` declaration's result (D18).
        rule KW_GROWN = "grown" not(ident)
        // `extern(library: …)` (ADR-324 D2): a name everywhere else, as the
        // four above are.
        rule KW_LIBRARY = "library" not(ident)
        rule KW_USE = "use" not(ident)
        rule KW_WHILE = "while" not(ident)
        rule KW_WITH = "with" not(ident)

        // **Every reserved word, in one rule** (ADR-298).
        //
        // UPPERCASE for the same reason the `KW_` rules are: this is lexical,
        // and a lowercase rule would let the generator insert the implicit
        // whitespace inside it.
        //
        // **The list is the Nikaia level and nothing else.** `rule`,
        // `boundary`, `fold`, `par_fold` and `unchecked` are the grammar
        // sublanguage's vocabulary - they are keywords inside a `grammar`
        // block and words a program may want everywhere else, so they are not
        // here. Reserving a word costs nothing before programs exist and
        // breaks them afterwards
        // ([ADR-298](../../../../docs/specification/adr/adr-298.md)).
        //
        // **`self` is deliberately absent**, and that is not an oversight. It
        // is the one keyword that *is* a name - `self.min` refers to it - and
        // `NAME` is the rule both for declaring a name and for referring to
        // one, so excluding it here would refuse every method body in the
        // repository. Declaring it is refused where the declaration is, by the
        // checker, which can say what is wrong.
        //
        // Order does not matter: every alternative carries its own `not(ident)`
        // boundary, so `throw` does not match the start of `throws`.
        // **Split in three** because the alternation the backend generates is a
        // tuple, and a tuple has a width the library implements `Alt` up to.
        // Twenty-eight was over it, which is what forced the first split;
        // thirty-one is further over. Nothing else distinguishes the parts.
        //
        // **And every arm hands back a `0` that nothing reads**, which is not a
        // style choice either: an alternation with no action generates a unit
        // expression per arm, and `clippy::unused_unit` refuses the whole macro
        // expansion for it. A value is the smallest thing that is not a unit.
        rule RESERVED -> u8 =
            w:RESERVED_A -> { w } | w:RESERVED_B -> { w } | w:RESERVED_C -> { w }

        rule RESERVED_A -> u8 =
            KW_AS -> { 0 }
          | KW_REF -> { 0 }
          | KW_CATCH -> { 0 }
          | KW_DSL -> { 0 }
          | KW_ELSE -> { 0 }
          | KW_ENUM -> { 0 }
          | KW_FALSE -> { 0 }
          | KW_FN -> { 0 }
          | KW_FOR -> { 0 }
          | KW_GRAMMAR -> { 0 }
          | KW_IF -> { 0 }
          | KW_IMPL -> { 0 }
          | KW_IN -> { 0 }
          | KW_LET -> { 0 }

        rule RESERVED_B -> u8 =
            KW_MATCH -> { 0 }
          | KW_MUT -> { 0 }
          | KW_NULL -> { 0 }
          | KW_PUB -> { 0 }
          | KW_RETURN -> { 0 }
          | KW_STRUCT -> { 0 }
          | KW_SYNC -> { 0 }
          | KW_THROW -> { 0 }
          | KW_THROWS -> { 0 }
          | KW_TRUE -> { 0 }
          | KW_USE -> { 0 }
          | KW_WHILE -> { 0 }

        // **Four words left this half**
        // ([ADR-298](../../../../docs/specification/adr/adr-298.md) D6): `loop`,
        // `const`, `macro` and `quote` are names now. They were reserved
        // *against* the possibility of a construct rather than for one, which is
        // the ground [ADR-298](../../../../docs/specification/adr/adr-298.md) D1
        // asks for — and reserving a word buys exactly one thing, which is the
        // sentence a reader who writes it gets. `NK1117` can say that sentence
        // about a name, so the words were paying for nothing (D2).
        //
        // **`with` stays because it is about to mean something**
        // ([ADR-118](../../../../docs/specification/adr/adr-118.md)), which is D3:
        // reserved *for* a construct is the one ground that holds.
        //
        // **`trait` is the one here that has a construct**
        // ([ADR-295](../../../../docs/specification/adr/adr-295.md) D6): it is in
        // this half because `RESERVED_B` is where the alternation's width broke
        // last time, not because nothing uses it. It is also the one word here
        // that was found as a *name* rather than reserved on purpose — `let trait
        // = 3` was a legal program that `rustc` refused about the generated file
        // ([ADR-298](../../../../docs/specification/adr/adr-298.md)).
        rule RESERVED_C -> u8 =
            KW_BREAK -> { 0 }
          | KW_COMPTIME -> { 0 }
          | KW_CONTINUE -> { 0 }
          | KW_TRAIT -> { 0 }
          | KW_WITH -> { 0 }
          // **Reserved with their constructs**
          // ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md) D1), which
          // is what tells them from the four above: a word reserved so that a
          // reader can be told something is one `NK1117`'s help can tell them
          // about instead ([ADR-298](../../../../docs/specification/adr/adr-298.md)).
          // The number that allowed it is **zero** - nothing in `examples/`, in
          // `tests/` or in the three pages writes either as a name.
          | KW_EXTERN -> { 0 }
          | KW_UNSAFE -> { 0 }
          // **And the word this record spends**
          // ([ADR-292](../../../../docs/specification/adr/adr-292.md) D12).
          // `overlap` was reserved before it had a construct; `select` gets
          // both at once, which is the case D3 of
          // [ADR-298](../../../../docs/specification/adr/adr-298.md) asks for.
          // The number that allowed it is **zero**: nothing in `examples/`, in
          // `tests/` or in the three pages writes it as a name.
          | KW_SELECT -> { 0 }
          // **`test`, with its construct**
          // ([ADR-269](../../../../docs/specification/adr/adr-269.md) D1).
          // Measured when the record was written: no name in the tree's
          // `.nika` files is `test`.
          | KW_TEST -> { 0 }
          // **`async`, the prefix that starts a task**
          // ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md)):
          // Part I's list has it since 0.0.1305. No `.nika` in the tree writes
          // it as a name; it appears only inside strings the lowering emits.
          | KW_ASYNC -> { 0 }
          // **`immutable`, with its binding**
          // ([ADR-389](../../../../docs/specification/adr/adr-389.md) D1). No
          // `.nika` in the tree wrote it as a name but a field of the checker's
          // own `CheckLocal`, renamed `without_mut` with this rule.
          | KW_IMMUTABLE -> { 0 }


        // The compiler's identifier.
        //
        // The backend's `ident` accepts a **leading digit** - `1` is an
        // identifier to it, and a grammar that wants otherwise says so, which
        // is what this rule is. Without it `1.5` parses as the field `5` of a
        // variable called `1`: harmless while the emitted text happens to read
        // back the same, and wrong the moment there is more after it -
        // `1.5e-4` came out as `1.5e - 4`, and `(2.0).sqrt()` would have been
        // a field access too.
        //
        // `not(digit)` consumes nothing and demands nothing, so it costs a
        // character comparison at the start of every name.
        //
        // **`not(RESERVED)` is the same shape and answers `open-decisions.md`
        // §7.** A reserved word is not a name, so `let fn = 3` - which used to
        // lower to `let fn = 3;` and be refused by `rustc` about the generated
        // file (Part III, C.1) - does not parse as a `let` of a name at all.
        // **A bare `_` is not a name**
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D6, D7): it
        // is the ignore pattern, it stands in the three positions that rule names
        // and nowhere else, and `x + _` therefore does not parse. It used to be an
        // ordinary name, which is how `let _ = f()` compiled and lowered to Rust's
        // own `_` - a value *discarded* where the source said *bound*, and for a
        // file handle or a lock guard that is a different program
        // (issue #209 found it and the record answered it).
        //
        // `_name`, `_0` and the `_000` of `1_000` stay names, which is what the
        // two lookaheads buy: a bare `_` is one not followed by an identifier or
        // by a digit.
        rule NAME -> Symbol = not(digit) not(RESERVED) not(UNDERSCORE) n:ident -> { n }

        rule UNDERSCORE = "_" not(raw_ident) not(digit)

        rule pattern_lit -> Expr =
            b:bool_lit -> { b }
          | s:str_lit -> { s }
          | c:char_lit -> { c }
          | n:int_lit -> { n }

        rule pattern_path -> Vec<Symbol> =
            head:NAME tail:path_segment* -> {
                let mut path = vec![head];
                path.extend(tail);
                path
            }

        // A pattern may write its type's arguments after the name
        // (ADR-generic-enums-v1 D9): `Mode[E]::Back(p)`, `lib::Mode[E]::Quiet`,
        // `Slow[E] { n }`.
        rule pattern_head -> (Vec<Symbol>, Option<PatternArguments>) =
            path:pattern_path written:pattern_arguments? -> {
                match written {
                    Some((types, tail)) => {
                        let after = path.len() as i64;
                        let mut whole = path;
                        whole.extend(tail);
                        (whole, Some(PatternArguments { after, types }))
                    }
                    None => (path, None),
                }
            }

        rule pattern_arguments -> (Vec<Type>, Vec<Symbol>) =
            types:generic_type_args tail:path_segment* -> { (types, tail) }

        rule ident_list -> Vec<Symbol> =
            head:NAME tail:ident_tail* -> {
                let mut names = vec![head];
                names.extend(tail);
                names
            }

        rule if_expr -> Expr =
            KW_IF cond:head_expr then_branch:block otherwise:else_branch?
            -> {
                Expr::If {
                    cond: nikaia_std::block::Boxed::new(cond),
                    then_branch,
                    else_branch: otherwise, id: NodeId::parsed()
                }
            }

        // **`else if` is an `else` whose block holds one `if`**
        // ([ADR-132](../../../../docs/specification/adr/adr-132.md) D1), with
        // that block's braces left out. Nothing is added to the language: the
        // chain *is* an `if` inside an `if`, so every rule of `if` holds at every
        // link - the condition's brace rule, the branches agreeing on one type
        // where the value is taken, a `return` leaving the function.
        //
        // `else if` is two words with whitespace between them and not a keyword,
        // which is what makes this one alternative rather than a word on the
        // reserved list ([ADR-276](../../../../docs/specification/adr/adr-276.md)
        // is what a keyword costs). The braced form comes first, because an
        // `else { … }` whose block *begins* with an `if` is a block and must stay
        // one - `{` cannot begin an `if`, so the order is a statement about
        // reading rather than a trap, and it keeps the plain form the cheap one.
        rule else_branch -> Block @=
            KW_ELSE b:block -> { b }
          | KW_ELSE i:if_expr -> {
                Block { stmts: vec![Spanned::new(Stmt::Expr(i), _state.user().cut(_span))] }
            }

        // Blocks are expressions (Part I, 3.1).
        rule block_expr -> Expr =
            b:block -> { Expr::Block(b, NodeId::parsed()) }

        // Part II 12.4: `select { … }`, where each **arm** is a branch and the
        // first to finish wins ([ADR-292](../../../../docs/specification/adr/adr-292.md)
        // D1).
        //
        // Not a block: an arm binds a name and then runs a block, and that is
        // the whole of why this costs a keyword, since no function parameter
        // can be given that shape.
        rule select_expr -> Expr =
            KW_SELECT "{" arms:select_arm+ "}" -> {
                Expr::Select(arms, NodeId::parsed(), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None), nikaia_std::block::Boxed::new(None), false)
            }


        // `head_expr` and not `expr`, for the reason `match`'s arms give: what
        // follows is `=>`, and a struct literal in the raced expression would
        // swallow the arm's body.
        rule select_arm -> SelectArm @=
            binding:select_binding "=" value:head_expr "=>" body:block ","?
                -> {
                    SelectArm {
                        binding,
                        value,
                        body,
                        at: crate::ast::offset(_span.start),
                        end: _state.user().cut(_span).end,
                    }
                }

        // `_` is [ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md) D6's
        // ignore pattern: a value **arrives** and is not wanted. It is tried
        // first, because `NAME` would otherwise have to decline it.
        rule select_binding -> Option<Symbol> =
            UNDERSCORE -> { None }
          | n:NAME -> { Some(n) }

        // Part III 15.1: `unsafe { … }`, the one place a call to an `extern`
        // name may stand ([ADR-c-boundary-v2](../../../../docs/specification/adr/adr-c-boundary-v2.md)
        // D3). A block with a value and no other rule - what is inside is
        // checked exactly as anything else is, and what the word buys is that
        // the boundary is visible *at the call*.
        rule unsafe_expr -> Expr =
            KW_UNSAFE b:block -> { Expr::Unsafe(b, NodeId::parsed()) }

        // **`S {}` is a struct literal too** (#726): a path and an empty pair
        // of braces on its line build a struct without fields, wherever an
        // expression stands - `throw Bad {}`, `return Bad {}`, `let b = Bad
        // {}`. Without this alternative the path was read as a value and the
        // braces as an empty block after it. The heads of `if`, `while`,
        // `for` and `match` use `head_expr`, which has no struct literal, so
        // their brace still opens the body.
        rule struct_lit -> Expr =
            name:type_name "{" fields:field_inits "}" -> {
                Expr::StructLit { name, fields, id: NodeId::parsed() }
            }
          | name:type_name same_line "{" "}" -> {
                Expr::StructLit { name, fields: Vec::new(), id: NodeId::parsed() }
            }

        rule field_inits -> Vec<FieldInit> =
            head:field_init tail:field_init_tail* ","? -> {
                let mut fields = vec![head];
                fields.extend(tail);
                fields
            }

        rule field_init_tail -> FieldInit = "," f:field_init -> { f }

        rule field_init -> FieldInit =
            name:NAME ":" value:expr -> {
                FieldInit { name, value: Some(value) }
            }
          | name:NAME -> { FieldInit { name, value: None } }

        // `Summary::new` is a path; `println(...)` a call; `acc` a variable.
        //
        // The trailing lambda belongs here as well as on a method (Kap 5.3):
        // `access_all(a, b) fn(x, y) { … }` (Part II, 12.3) is a call whose
        // last argument stands
        // outside the parentheses, and without this the lambda is a statement
        // of its own and the call is made with one argument fewer - which
        // type-checks in Rust often enough to be a different program rather
        // than an error.
        //
        // A lambda with no parentheses before it is the *only* argument, so
        // `tasks::run fn(s) { … }` is a call even though `tasks::run` on its
        // own is a path. Nothing else can follow a path here, so the optional
        // lambda cannot take a `{` that belonged to something else: it has to
        // start with the keyword `fn`.
        //
        // **`f[T](…)` fills the type parameters in order**
        // ([ADR-type-kinds-v1](../../../../docs/specification/adr/adr-type-kinds-v1.md) D9): the
        // `[…]` is read only where a `(` follows it on the line, and kept as
        // the index of the name it follows, so the checker tells a generic
        // function's type arguments from an index into a value.
        rule path_expr -> Expr @=
            head:NAME tail:path_segment* types:type_arguments? args:called?
            lambda:trailing_lambda?
            -> {
                // A call stands where its callee begins, in a chain and in an
                // operation too, which span only themselves (#4753).
                let at = _state.user().cut(_span);
                let mut segments = vec![head];
                segments.extend(tail);
                let mut base = if segments.len() == 1 {
                    Expr::Variable(segments[0], NodeId::parsed())
                } else {
                    Expr::Path(segments, NodeId::parsed())
                };
                if let Some(index) = types {
                    base = Expr::Index { base: nikaia_std::block::Boxed::new(base), index: nikaia_std::block::Boxed::new(index), id: NodeId::parsed() };
                }
                match (args, lambda) {
                    (Some((mut args, config)), lambda) => {
                        args.extend(lambda);
                        Expr::Call {
                            func: nikaia_std::block::Boxed::new(base),
                            args,
                            config, id: NodeId::parsed().at(at.start, at.end)
                        }
                    }
                    (None, Some(lambda)) => Expr::Call {
                        func: nikaia_std::block::Boxed::new(base),
                        args: vec![lambda],
                        config: Vec::new(), id: NodeId::parsed().at(at.start, at.end)
                    },
                    (None, None) => base,
                }
            }

        rule type_arguments -> Expr =
            // **A part that spells a type with parts is read as that type**
            // (#3610): `make[Slot[i64]](3)` and `make[(i64, String)](3)`; a
            // tuple is one part here, where the list still says how many
            // were written.
            same_line "[" head:expr tail:call_args_tail* ","? "]" peek("(") -> {
                let mut args = vec![head];
                args.extend(tail);
                let words = _state.interner.clone();
                bracket_arguments(args, &words, &mut |text| words.intern_string(text))
            }
          // A type no expression spells (`id[i64?](null)`, ADR-type-kinds-v1 D9,
          // #1079): tried after the expressions, so `f[T](…)` and
          // `list[i](…)` keep their parse.
          | same_line "[" tys:type_refs "]" peek("(") -> {
                let mut args: Vec<Expr> =
                    tys.into_iter().map(|ty| Expr::TypeArgument(ty, NodeId::parsed())).collect();
                if args.len() == 1 {
                    args.pop().unwrap()
                } else {
                    Expr::Tuple(args, NodeId::parsed())
                }
            }

        rule bool_lit -> Expr =
            KW_TRUE -> { Expr::LitBool(true, NodeId::parsed()) }
          | KW_FALSE -> { Expr::LitBool(false, NodeId::parsed()) }

        // Part I 2.3. Beside `bool_lit` because it is the same kind of thing: a
        // word the grammar knows, which is why it is a reserved word
        // ([ADR-298](../../../../docs/specification/adr/adr-298.md) D1) - read
        // as a name it would be `NK1117`, and read as a name that *is* declared
        // it would be a different program.
        rule null_lit -> Expr = KW_NULL -> { Expr::LitNull(NodeId::parsed()) }

        // Kap 2.5. `f` before the quote is what makes a string *code* - without
        // it the braces are braces (ADR-309). UPPERCASE, so the `f` and the
        // quote are one token: `f "x"` with a space is the variable `f`
        // followed by a string, and reading it as an interpolation would make
        // whitespace change what a program means.
        //
        // **And the holes are parsed here** ([ADR-309](../../../docs/specification/adr/adr-309.md)
        // D1): the body is text and holes, and a hole's expression is the
        // ordinary `expr`, so every walk sees it as a child of the literal, and
        // the emitter builds the format string from the parts (D5).
        rule F_STRING -> Expr =
            "f\"" parts:F_PART* "\"" -> { Expr::LitInterpolated { parts, id: NodeId::parsed() } }

        rule F_PART -> crate::ast::FPart =
            t:F_TEXT -> { crate::ast::FPart::Text(t) }
          | h:F_HOLE -> { h }

        // Text as written: an escape whole, and `{{` and `}}` doubled - the
        // body is transcribed into a format string, which spells them so.
        rule F_TEXT -> String =
            s:text(F_TEXT_CHAR+) -> { s.to_text() }

        // `\u{…}` first: its braces belong to the escape, not to a hole
        // (Part I 2.5).
        rule F_TEXT_CHAR -> () =
            "\\u{" (not("}") any)* "}" -> { () }
          | "\\" any -> { () }
          | "{{" -> { () }
          | "}}" -> { () }
          | not("\"") not("{") not("}") not("\\") any -> { () }

        // A hole: `{`, an expression, and what follows its `:`. Lexical, so
        // the whitespace after the expression is said (`WS`); the expression
        // skips its own. The `:` is the first one the expression does not
        // take, which is Part I 2.5's *first colon not inside a call or an
        // index* said by the grammar.
        rule F_HOLE -> crate::ast::FPart @=
            "{" e:expr WS spec:F_SPEC? "}" -> {
                crate::ast::FPart::Hole {
                    expr: e,
                    spec: spec.map(str::to_text),
                    at: crate::ast::offset(_span.start),
                }
            }
          // **A hole is code** (D3): a string inside one is written with plain
          // quotes. The `\"` a hole used to need is not code, and is named.
          // Each is asked by a lookahead first, so a hole that is closed and
          // does not parse keeps the expression's own error; then read up to
          // what it found, so the refusal stands where the expression stopped
          // and wins there.
          | "{" peek(((not("}") not("\\\"") not("\"") any)* "\\\""))
                (not("}") not("\\\"") not("\"") any)* => fail(
                "A hole in an `f\"…\"` is code, so a string inside it is written with \
                 plain quotes: `f\"{greet(\"Ada\")}\"`, not `\\\"`."
            ) -> { crate::ast::FPart::Text(String::new()) }
          // Asked, not read: the refusal stands on the `}` itself.
          | peek("}") => fail(
                "This `}` has no `{` before it. Write `}}` for a literal brace."
            ) -> { crate::ast::FPart::Text(String::new()) }
          // A `{` the string ends inside of: the quote comes before any `}`.
          // Only then, so that a hole that is closed and does not parse keeps
          // the expression's own error.
          | "{" peek(((not("}") not("\"") any)* "\""))
                (not("}") not("\"") any)* => fail(
                "A `{` in this string is never closed. Close the hole with `}`, or \
                 write `{{` for a literal brace."
            ) -> { crate::ast::FPart::Text(String::new()) }

        rule F_SPEC -> &'a str =
            ":" s:text((not("}") any)*) -> { s }

        // `@=` for the position, as `list_lit` has it and for its reason: what
        // the literal lowers to is its use's answer (ADR-text-representation-v2 D4).
        rule str_lit -> Expr @=
            s:STRING -> { Expr::LitStr { text: s, id: NodeId::parsed() } }

        // Its own rule rather than an alternative inside `str_lit`, and the
        // reason is the error message: a rule whose body is one sequence
        // reports what it can start with, so `"` stays in the "also possible
        // here" list and `f` joins it. Folded into `str_lit` both disappear,
        // which Part III C.2 would not forgive.
        //
        // **Not reachable from `literal_expr` or `pattern_lit`**, and
        // deliberately: a Kap 5.1 default and a `match` pattern are constants,
        // and `f"…"` is a call to `format!`. The grammar is where that is said.
        rule f_str_lit -> Expr =
            s:F_STRING -> { s }

        // Kap 2.2. Lexical, and the body is kept as written - a `'\n'` is two
        // characters here and one in the value, and the language below reads
        // the same two. Deciding what they mean would be decoding done twice.
        // **Several scalars are read, and the checker decides** (ADR-320
        // D8): one that NFC composes from two is that one, anything else is
        // refused in words (`NK1212`) rather than as a token that never ends.
        // A line break ends the attempt, so a stray `'` does not swallow the
        // file up to the next one.
        rule CHAR -> String =
            "'" parts:CHAR_BODY+ "'" -> { parts.into_iter().collect() }

        rule CHAR_BODY -> String =
            "\\" c:any -> {
                let mut s = String::from("\\");
                s.push(c);
                s
            }
          | not("'") not("\n") c:any -> { c.to_text() }

        rule char_lit -> Expr =
            c:CHAR -> { Expr::LitChar(c, NodeId::parsed()) }

        // **The four spellings are one rule and it is written in Rust**
        // ([ADR-285](../../../../docs/specification/adr/adr-285.md)): see
        // `number_lit` above for why.
        rule int_lit -> Expr =
            n:number_lit -> { crate::ast::numbered_int_literal(n.0, n.1, NodeId::parsed()) }

        // **A tuple's part is a plain run of digits** and takes neither form:
        // `t.0` is a *field name* that happens to be a number
        // ([ADR-patterns-v1](../../../../docs/specification/adr/adr-patterns-v1.md)), so a
        // separator in it would be a separator in a name.
        rule digits -> String =
            d:digit1 -> { d.to_text() }

        // A run of decimal digits with D1's separator in it, and the separator
        // is not in what comes back (D3). What `FLOAT` counts in: `1_000.5` is
        // a number and `1_000` beside `.5` is two.
        rule DIGITS -> String =
            head:digit1 rest:DIGIT_GROUP* -> {
                let mut all = head.to_text();
                for group in rest {
                    all.push_str(&group);
                }
                all
            }

        rule DIGIT_GROUP -> String = "_" d:digit1 -> { d.to_text() }
    }
}
