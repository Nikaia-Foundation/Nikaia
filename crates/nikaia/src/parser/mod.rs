#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/parser/mod.rs
use crate::ast;
use anyhow::Result;
use nikaia_compiler::parser_grammar::ParserGrammar;
use nikaia_std::parsing::{InternerContext, Symbol};

/// **The words this language keeps for itself** (ADR-298): `tools/parse_errors.nika`'s.
pub use nikaia_compiler::parse_errors::RESERVED_WORDS;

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
    /// (ADR-contracts-v1 D19).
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
    /// a build-time run's, which compiles none (ADR-testing-v1 D1), and each run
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
            proof_handed: nikaia_std::lock::Once::new(),
            bounds: crate::BoundsHeld::none(),
            next_id: nikaia_std::lock::Crossing::new(self.next_id.get()),
            expr_spans: self.expr_spans.clone(),
            weights: self.weights.clone(),
            origin: self.origin.clone(),
            spreads: self.spreads.clone(),
            spread_left: self.spread_left,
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
    // What the grammar left unread stands from `read` on.
    let (expr, read) = nikaia_std::grammar::parse_in(input, interner, ParserGrammar::parse_hole())
        // A hole has no line of its own to show, so its way out is said beside
        // the headline, where the lowering's message about the hole carries it.
        .map_err(|e| {
            let finding = nikaia_compiler::parse_findings::parse_findings_of_a_hole(&e, input);
            let said = std::iter::once(&finding.message)
                .chain(&finding.help)
                .map(|part| crate::diagnostics::said(part))
                .collect::<Vec<_>>()
                .join(" ");
            crate::diagnostics::refuse(said)
        })?;

    if (read as usize) < input.len() {
        return Err(crate::diagnostics::refuse(format!(
            "`{}` isn't part of the expression.",
            &input[read as usize..]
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
    let interner = InternerContext::new();
    let program = nikaia_std::grammar::parse_in(input, &interner, ParserGrammar::parse_program())
        // A refusal and not a failure of this compiler: the program is what is
        // wrong, so it leaves without a backtrace (`diagnostics::Refused`).
        .map_err(|e| {
            refuse_parsing(
                nikaia_compiler::parse_findings::parse_findings_of(&e, input),
                input,
            )
        })?;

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
        proof_handed: nikaia_std::lock::Once::new(),
        bounds: crate::BoundsHeld::none(),
        next_id: nikaia_std::lock::Crossing::new(after_ids),
        expr_spans,
        weights,
        origin: nikaia_compiler::source_place::source_nowhere(),
        spreads,
        spread_left: numbered.spread_left,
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
    let words = InternerContext::new();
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
/// `tests` each whose own test program it is (ADR-testing-v1 D14).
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
    let words = InternerContext::new();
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
    // ADR-contracts-v1: a struct's rules, written out as the `assert`s they mean at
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
