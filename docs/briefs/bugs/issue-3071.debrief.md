1. **Most cost:** `nikaia fmt` re-indented hundreds of untouched lines (the bodies after multi-line `if` conditions) in emit_function, keeps, ledger and views.nika. To commit only my hunks I formatted copies of HEAD, diffed them against my formatted files, restored HEAD with `git show` and patched my hunks back in. After that, the `??` refusal in a `for` head (`?? return null` there draws "`??` needs a fallback"), which took one extra fmt round.
2. **Looked up:** every reader of the `returns` text. The issue named emit_function, keeps and views only as "suspected"; I found the readers with grep for `ref(` in the compiler's `.nika` files. I also had to find which committed `nikaia.contracts` files hold the key: std, benches/lowering, packages yaml, db, logic and rod, examples/inventory, and tests/compiler.
3. **Checks run:**
   - Old binary, then the build, then the new binary's `lower-std`; one more round to confirm the fixpoint.
   - The new test on the unfixed compiler (it failed, as it should), then with `--both-settings`.
   - `it` filters for ledger_spelling, result_source, keeps, stored_views and borrowed_subject: 153 passed.
   - clippy, `nikaia build` of packages/yaml, and pre-push.
   - Wasted: the md5 recheck of the fixpoint was more than needed, since a `git status` of `lowered/` would have done.
4. **One change:** in builder.md, say that `nikaia fmt` drifts on files that are not in its style. Commit only your own hunks, and give the fmt(HEAD) vs fmt(mine) diff recipe.
5. **What the issue lacked:**
   - `broke I7`: the readers in the Found were marked suspected with no check named to settle them. All four turned out to read the `ref(` text.
   - `knowledge: Ledger | committed ledgers outside std (packages/*, examples/inventory, benches/lowering, tests/compiler) hold the `returns` key and must be respelled with any spelling change.`
6. Fact: Core | `nikaia fmt` on compiler `.nika` files rewrites untouched multi-line `if` continuations; commit only your hunks (diff fmt(HEAD) against fmt(yours) and patch HEAD).
   Fact: Syntax gaps | `for x in e ?? return null {` is refused ("`??` needs a fallback"); bind the value with `let` first.
7. Fact: Ledger and bounds proofs | The `returns` key is parsed in one place, `returns_sources` in ledger.nika (`path: from a | b` and whole `from a | b`). It is written by `rsrc_returns_text` (views.nika) and ledger_text.nika (2026-12-14, 91a12161).
   Fact: Ledger and bounds proofs | The signature's `ref(a | b)` inside a result type is a separate spelling (ledger.nika `replace_ref`) and is not the `returns` key (2026-12-14, 91a12161).
