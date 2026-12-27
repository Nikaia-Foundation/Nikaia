1. **Most cost:** `$NIKAIA_OLD` held #4604's uncommitted change, so two build cycles failed in `view_changes.rs`; I first blamed the shared sources, wrongly. After that, the cold build in a private copy (about 13 minutes) and four more cycles, two of them for my own slips (a dead helper, two unproved subtractions).
2. **Looked up:** how an untyped set's hasher is lowered (`TrustedSet`), when `number_lets` reaches a `let`, where open numbers are settled, and that `target/check-tree` holds a clean compiler.
3. **Checks:** probe matrix, both new tests on old and new compiler, 2388 tests, then 1335 on the final binary, clippy, unproved, warnings, pre-push. Wasted: two cycles and the first baseline on the dirty binary, a pre-push I stopped, and most of the 2388-test run, since pre-push's `expectations` repeats 1277 of them.
4. **One change:** have the driver build `$NIKAIA_OLD` from a clean tree, and have the brief list leftover uncommitted files with their issue.
5. **Issue lacked:**
   - `rules-gap`: the decision did not say what happens to an element whose type the `let` can't be given (a float, a type parameter, text in a tuple), nor to a set inside a tuple.
   - `knowledge: Lowering and lower-std | An untyped HashSet is lowered as collections::TrustedSet::default(), so a type written on its let must leave the hasher open, collections::HashSet<T, _>.`
6. **Traps:**
   - Fact: Core | `$NIKAIA_OLD` may be built from a dirty checkout: run its `lower-std` over a `git archive HEAD` copy first, and if any lowered file moves, use `target/check-tree/target/fast/nikaia` after the same test.
   - Fact: Core | When a cut run left hunks in files you change, build HEAD plus your hunks in a private copy, with `target/fast/build` copied minus `nikaia` and `nikaia-compiler`, and stage the shared files from it under `Partial:`.
   - Fact: Lowering and lower-std | `facts.number_lets` is keyed by a `let`'s byte, but an open number made at a `push` or `insert` is keyed by that statement, so its type is written nowhere.
   - Fact: Core | Run `scripts/unproved.nika -- --check` and clippy before the long test run: a plain `a - b - 1` counts as two new overflow sites.
7. **Work area (typing of empty collections):**
   - Fact: Empty collections | The marks are `empty_lists`, `empty_types`, `set_numbers` and `text_sets` in `check_flow.nika`, set in `check_core_stmt_let`, kept by `check_core_method_an_empty_map_read`, typed in `check_core_call_on_set_asked`, and refused at the end of `check_function.nika`.
   - Fact: Empty collections | The tests that name a set, a map, `[]` or `null` were 1335, all green on 2026-12-26 at 1ff22318e5; the compiler's unproved overflow count was 950, equal to the ledger.
