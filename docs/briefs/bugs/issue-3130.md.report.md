Result: done
Files: crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_catch_at_the_tail_of_a_task_statement_drops_its_value.nika tests/compiler/tests/a_catch_at_the_tail_of_a_task_statement_drops_its_value.stdout
Commit: checker: a catch at the tail of a task started as a statement drops its value
Body: Cause traced: `async fn { … }` parses as `Expr::Async(closure)` (not `Expr::Spawn`), and its arm in check_core_value_of (check_core_expr.nika) walked the lambda without passing on the statement's `discarded` mark, so the tail `catch` took the NK1103 check #3127 added. Now a discarded `async fn { … }`, and a discarded `async(detached) fn { … }` (`Expr::Spawn`), mark their body's tail catches dropped via check_core_stmt_tail_catches_unused (through blocks, `if` and `match` arms); the #885 dropped-catch lowering then compiles (no NK1343). Probe from the issue: before NK1103 at 5:39, now exit 0. A used task value (`let v = async { side(); async fn { fails(5) catch { side() } } }`) is still NK1103.
Fixes: #3130
Tests: new tests/compiler/tests/a_catch_at_the_tail_of_a_task_statement_drops_its_value (--both-settings ok; on $NIKAIA_OLD `check` gives 6 NK1103, one per shape); a_catch_fallback_* (2) ok; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `catch` whose fallback ends in a statement at the tail of a task started as a statement (`async fn { f() catch { log() } }`, `async(detached) fn { … }`) runs: the task's value is dropped, as a statement's is.
Issue: wrong I7: the suspected check_core_ops_spawn/check_core_ops_task is not the path; `async fn { … }` is `Expr::Async`, checked in check_core_value_of's `Expr::Async` arm, and the lowering of the dropped catch needed no change
Friction: none
Disk freed: none (target/nikaia-project-tests 2.7G, / 8.7G free, no new entry over 100 MB)
Reviewed: 042ff55f2f9681eaae46f99730c99b45819e3c692505da87430c8b49639ed0be
Pushed: local 57acb79b2ef653d9c9efbe26fd0f17978d0500b6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
