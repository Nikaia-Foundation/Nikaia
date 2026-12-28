1. **Most time:** two background build cycles of about 10 minutes each: the first cycle, then the fixpoint round. The second test program failing on NK1179 (a `ref Array` field filled from a local) cost one extra try.
2. **Looked up:** how a copy holding a view field must be filled (a `comptime` value, found in `a_small_copy_of_views_takes_self_by_value.nika`). That a method returning `ref String` draws NK1261 (`ref` is redundant). Where `a_copied_part` lives (`check_types.nika`).
3. **Checks run:**
   - The cycle and the fixpoint round.
   - The issue's probe and the test, blessed with `--both-settings`.
   - The fails-before run on `$NIKAIA_OLD`.
   - `nikaia fmt`, `cargo fmt --all`, clippy on `nikaia-compiler`, and pre-push with expectations.

   None was wasted. Clippy ran over lowered Rust that had been formatted, so it was likely redundant.
4. **Change that would have saved most:** a line in builder.md saying a merged program test is easiest written as the source text embedded in a string, then `run` + `lower` (the pattern the old test used).
5. **What the issue lacked:**
   - `wrong I5`: it counts 19 twins. That is 19 `__lent(` text sites; there are 9 methods.
   - `rules-gap`: the *Done when* asks for a `Found:` line per changed method, but `Found:` lines are filed as issues, so a list of methods belongs in a `Comment:`.
   - `knowledge: Lowering | A copy that holds a view (a ref field) handing back a result that does not copy could take a lifetime from self, so it keeps &self; the twin never covered such types.`
6. **Traps for the next builder:**
   - `Fact: Checker and views | A struct with a ref Array[T] field must be filled from a comptime value in a probe (a local list draws NK1179).`
   - `Fact: Core | git rm --cached stages the deletion; commit.nika refuses staged files, so delete with plain rm and list both paths under Files:.`
7. **For the next builder in this area:**
   - `Fact: Lowering | the by-value self rule is CheckState::lent_by_value (check_copies.nika) -> facts.by_value_self -> emit_function.nika's params; test a_small_copys_self_is_lowered_by_value.nika (2026-12-19, ba1738a1).`
   - `Fact: Lowering | after #3995, lower-std writes 0 __lent( sites; 9 compiler methods took self by value through the twin and now take it through the checker's rule (2026-12-19, ba1738a1).`
