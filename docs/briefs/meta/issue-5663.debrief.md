1. **Cost:** the probe matrix (about 40 shapes) and the later shapes it exposed (runs before the keeping use, `[g, g]`, NK2202 in `sync`). At the end, two `scripts/warnings.nika` runs of about 10 minutes each (the first one's result was cut by my `tail`), and an extra build cycle for `WALK_VERSION`. The early turns I know only from my summary.
2. **Looked up:** Part I 5.3/5.4 C and ADR-lambdas-v2 D5; the look-ahead in `check_core_stmt.nika`; the `WALK_VERSION` rule; open neighbours #5502, #4930, #5427, #5545 and #620.
3. **Checks:** filters lambda, kept, function_value, sync_function, closure, assign, code and push; the new tests on the old binary; clippy, `unproved`, `lower-std`, warnings and `pre-push`. Wasted: my own warnings runs, since `pre-push` does that check; the `code` and `push` filters, whose two reds are only the missing `ssh-keygen`; one `pre-push` after a failed `git add`.
4. **One change:** builder.md should say to run `pre-push.nika` on the staged files before the last build cycle, and that it includes the warnings census. That would have saved a cycle and both warnings runs.
5. **Issue lacked:**
   - `knowledge: Lowering | An untyped let of a lambda gets its type from the look-ahead check_core_stmt_lambda_by_use, which must know every place that keeps the lambda.`
   - `rules-gap`: it named only the typed `let`; assignment, `return`, field, list and `push` keep a lambda too.
   - The suspected missing `.await` was right in effect, so not `wrong I7`.
6. **Traps:**
   - Fact: Core | Any edit to `bounds_basic.nika`, even one only the checker uses, turns `walk-version` in `pre-push` red, so raise `WALK_VERSION` (`y` if kept walks still hold) before the last cycle.
   - Fact: Core | `pre-push.nika` already runs the warnings census on staged files, so a separate `scripts/warnings.nika` run over compiler files (about 10 minutes) is not needed.
   - Fact: Core | `git add` with a path whose deletion is already staged fails whole and stages nothing.
   - Fact: Core | `nikaia test --bless` writes a refusal only into an existing `.stderr`, so `touch` it first.
7. **Same area:**
   - Fact: Function values and lambdas | Key places: `check_core_stmt_placed_by`/`placed_in` (look-ahead), `check_core_a_kept_let_lambda` in `check_core_leaves.nika` (keeping), `lambda_runs` in `check_flow.nika` (earlier runs).
   - Fact: Function values and lambdas | `nikaia test --both-settings --filter lambda` ran 168 tests, all green (2026-12-27, run of #5663, before the walk-version raise; 12 `a_let_lambda` tests green after it).
   - Fact: Function values and lambdas | A pausing `map` over a list literal in the chain is still NK1343 (#5502), and since 2909f12260 (2026-12-27) a lambda kept later reaches it too.
