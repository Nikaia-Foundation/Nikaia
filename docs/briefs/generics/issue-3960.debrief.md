1. **What cost the most:** about 40 minutes of build cycles, mostly the first `lower-std` after the `ast.nika` change. Second was getting rid of the `nikaia fmt` hunks nobody wrote: fmt re-indents unchanged lines in HEAD's own files. Third was tracing the missing `&` on bracketed calls, about 10 turns.
2. **What I looked up that the brief could have handed me:**
   - the bound lookup is `bound_that_answers` (`check_decls.nika`), with its caller in `check_core_call_on.nika`;
   - `types.nika` `generic_names` and `bounds_of` decide whether a type name is known;
   - `CheckState` is built in Rust (`check/core.rs`);
   - `emit_bounded` has five callers;
   - `parser_grammar.nika` mirrors the Rust grammar.
3. **Checks run:** three build cycles, the fixpoint, clippy twice, 300 program tests at both settings, 23 `it` tests, and pre-push twice.
   - Wasted: the `parser::` unit-test run, which ran 0 tests.
   - Wasted: the first pre-push, red only because the lowered set was split between two commits.
   - The first clippy was needed: it caught an unused `mut` in a lowered file.
4. **One change that would save the most:** builder.md should say that pre-push's `lowered-digest` step and the test `lowered_digest_names_its_set` turn red while the tree holds a second commit's lowered files, and that `commit.nika` writes the right digest.
5. **What the issue lacked:**
   - `wrong I4a`: To build 2 says NK1130 compares the `impl`'s method types with the trait's, but `traits.nika` checks only which methods exist.
   - `wrong I11`: the bound lookup is in `check_decls.nika` and `check_core_call_on.nika`, not `check_lookups.nika`.
   - `broke I5`: there is no probe for the *Done when* call `size[Shelf[String], String](s)`, which already failed on HEAD (no `&` on the lent argument).
   - `knowledge: Checker and views | A trait method's contract types its parameter as Ty::Named "T" (declared_trait_method), so a call through a bound has to swap named types, not Ty::Var.`
6. **Traps the next builder will meet:**
   - `Fact: Core | nikaia fmt of HEAD's check_core_call_on.nika, emit_item.nika and six more compiler files rewrites hundreds of untouched lines (HEAD's binary too), so keep only your hunks by applying diff(fmt(HEAD), fmt(yours)) to HEAD's text.`
   - `Fact: Core | A test run in tests/compiler can rewrite the toolchain line of tests/compiler/nikaia.lock; restore it, never commit it.`
   - `Fact: Lowering and lower-std | A new CheckState field also needs its initializer in crates/nikaia/src/check/core.rs.`
7. **What the next builder in this area needs first:**
   - `Fact: Parser nodes that change | Since e4c29754 (2026-12-16) Item::Trait has generics, Item::Impl has trait_args, and GenericParam.bound_args holds one list per bound beside bounds; a full pattern of these variants needs the new field or ..`
   - `Fact: Checker and views | bound_replacements (check_decls.nika) reads only this file's traits; carrying a trait's parameters across files and packages (D8) starts in ledger_items.nika's Item::Trait arm and ledger.traits.`
   - `Fact: Checker and views | emit_item_bounded (emit_item.nika) writes a bound with its arguments; emit_bounded_with (emit_below.nika) takes them already spelled.`
