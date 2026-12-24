1. **Most time:** two full cycles (`lower-std`, build, clippy, pre-push with 1090 expectations), one for the operator chains and one for the cast chains. No search was needed, since the cause in the issue was right.
2. **Looked up:** the operator rules in `parser/mod.rs` and their second copy for `if`/`while` heads (`head_or` to `head_mul`), what `Trivia::cut` does, and the walk test of #5038 as a model.
3. **Checks:** both new tests on the old and new compiler, `check_walk`, `it` filters (86, then 94 passed), clippy twice, pre-push twice. Wasted: two `nikaia test --details` calls, refused without `--known`, so the cast test first ran only after the full cycle. It then failed on `i16`, which is no Nikaia type; the pre-push run was made with that broken test staged, and afterwards I repeated only its `fmt` step.
4. **One change:** `builder.md` should say to run a new test on `$NIKAIA_OLD` before the cycle starts; that shows a wrong probe in seconds.
5. **Issue:**
   - `rules-gap`: it did not name the second copy of the operator rules for `if`/`while` heads, which needed the same change.
   - `rules-gap`: it did not name the sibling fold with the same gap, the cast chain in `cast_expr_bare` and `head_cast_bare`.
6. **Traps:**
   - Fact: Core | `nikaia test --details` is accepted only together with `--known`; a plain `nikaia test --filter NAME` already prints the expected/printed diff.
   - Fact: Core | The expression rules exist twice in `crates/nikaia/src/parser/mod.rs`, `or_expr` to `cast_expr` and `head_or` to `head_cast` for `if`/`while` heads, so a change to one level is made in both.
7. **Same work area:**
   - Fact: Parser spans and `check --walk` | A node's place is set by `ast::spanned` in the grammar rule or by `.at(start, end)` in the folds of `crates/nikaia-compiler/src/tree_build.nika`; a node left with a bare `NodeId::parsed()` shows the enclosing expression's or statement's place.
   - Fact: Parser spans and `check --walk` | `Trivia::cut(_span)` gives a rule's span without trailing blanks and comments; `Expr::Binary`'s own `span` is the operator with its right operand, untrimmed, and is read as a key by its start, so it stays as it is.
   - Fact: Parser spans and `check --walk` | The tests are `check_walk` and the three `*_own_place` programs in `tests/compiler/tests/`, run with `nikaia test --both-settings --filter own_place` (3 passed, 2026-12-24, bf59441f).
