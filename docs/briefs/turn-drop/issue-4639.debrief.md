1. **Most time:** one 20m20s run (2026-12-22): rebuild, clippy, about 300 tests at both settings, unit tests. It was needed because clippy refused the parentheses the lowering writes around `args[0]`. Splitting the work into two commits also cost an extra `lower-std` and a second pre-push.
2. **Looked up:** where a function's throw set is computed (`throws_infer` in `crates/nikaia/src/ledger_columns.nika`), the pass order in `ledger_items.nika`, and the race syntax `task::Race::FirstEnds`.
3. **Checks:** a probe matrix of about 30 shapes, old and new binary, `--known`, both-settings tests, clippy, two pre-pushes. Wasted: one test pass with `--skip`, which `nikaia test` refuses (my `grep` hid the error); `--lib contracts::`, which matched 0 tests; and an `fmt` of `emit_core_flow.nika` that I had to undo.
4. **One change:** `builder.md` should say to run clippy right after the first build, before any long test run, and should drop the `--skip` advice.
5. **Issue:**
   - `wrong I7`: the checker and the emitted lambda agree; the ledger's throw set never counted a `par_iter` element's `task::OverBudget`.
   - `wrong I5`: a `Vec[i64]` round is listed as working, but one that pushes in a loop fails.
   - `knowledge: Checker and views | A function's emitted error type comes from the ledger's throw set (throws_infer in ledger_columns.nika), not from the checker's guarded set, so a new implicit failure needs both.`
6. **Traps:**
   - `Fact: Core | nikaia test has no --skip flag; filter its output so that "error:" lines still show.`
   - `Fact: Lowering | Clippy refuses the unused parentheses lowered from args[0] in a call in crates/nikaia/src/lowered, because unused_parens is allowed only in crates/nikaia-compiler; iterate over args instead.`
   - `Fact: Core | Running tests/compiler with another rustc rewrites the toolchain line of tests/compiler/nikaia.lock; check git status after the last test run.`
7. **Same area:**
   - `Fact: Throw sets and par_iter | Key files: ledger_columns.nika (throws_infer, over_budget), throws.nika, panics.nika (places_of_task), check_core_call_on.nika (budgeted_lambdas, blocked_lambdas), emit_sums.nika.`
   - `Fact: Throw sets and par_iter | A failing walk ended inside another step's lambda is still NK1343 (2026-12-22, 00b238e9); suspected start: a_walk_of_a_failing_sequence in check_fallible.nika.`
