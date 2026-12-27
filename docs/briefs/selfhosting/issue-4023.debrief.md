1. **Most turns:** getting the AST rewrite into Nikaia. Assigning a match binding of a `mut` scrutinee (`func = Expr::Path(..)`, `name = intern(..)`) either reached rustc as an `&mut` mismatch (NK1343) or silently changed only a local copy. I needed about five cycles to settle on the "read first, then rebuild the scrutinee" idiom from `tr_leaving`.
2. **Looked up:** how `type_rules.nika` rewrites nodes in place (`tr_expand`, `tr_leaving`). I also had to find the shape of `library.types` for std enums, how `unaliased_in` resolves `use ... as` aliases, and the `self_hosting.py` row format. The brief could have named `tr_leaving` as the model for any rewrite that replaces a node.
3. **Checks:** old `lower-std`, build, fixpoint `lower-std` and the two new tests (also on the old binary), plus the `it` tests `process_exit`, `anonymous_constructors` and `error_sums`. Then fmt, clippy and pre-push. None was wasted. Only the alias-pattern case in the first test draft cost a test run, because it failed for a reason that had nothing to do with the short form.
4. **One change:** add a builder-facts line on how to replace an AST node in a `.nika` pass: match, copy the parts out, then assign a rebuilt node to the scrutinee. Never assign a binding.
5. **What the issue lacked:**
   - `knowledge: Lowering | assigning a binding of a match on a mut value draws NK1343 (or changes only a copy for Copy types); replace the node by assigning the scrutinee, as tr_leaving does.`
   - `rules-gap`: the issue's examples put the `use std::process as proc` alias in patterns and in `throw`, and both fail for reasons unrelated to this issue. A probe of each example on HEAD would have shown that.
   - `knowledge: Core | a new compiler .nika file needs a row in scripts/self_hosting.py.`
6. Trap lines for the next builder:
   - `Fact: Lowering | a binding assigned inside a match on a mut AST node is either refused by rustc (NK1343) or a silent local copy; rebuild the node and assign the scrutinee instead (type_rules.nika tr_leaving).`
   - `Fact: Lowering | NodeId has no clone; to extend a Path, push onto its segments in place rather than rebuilding it.`
   - `Fact: Syntax gaps | collect::[Vec[T]]() does not parse; write the type on the let instead.`
7. Work-area lines (no topic section was named):
   - `Fact: none` for figures: I measured none.
   - `Fact: Lowering | one_variant.nika (ov_expand) runs as a pass over the parsed items before checking, and crates/nikaia/src/one_variant.rs only calls it and raises NK1252 via diagnostics::refuse_finding (2026-12-18, 4d198d36).`
