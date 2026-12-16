Result: done
Pushed: local 00a015d4f14180f7971727e9a80a8e7f52183f44
Gate: green
Tests: known defect a_loop_left_by_a_coalesce_break_can_reach_its_end moved into tests/ by `nikaia test --known` (gave NK1343 before, NK1391 now; no known defect left names #3695); new a_result_loop_left_by_a_coalesce_break_hands_back_nothing.nika (.stderr NK1104; NK1343 on the pre-fix binary) and an_inner_loops_coalesce_break_leaves_only_it.nika (.stdout; an inner loop's `?? break` does not leave the outer `while true`, stays accepted; passed before too), all --both-settings ok; --filter never 27 ok, coalesce 49 ok, tuple 103 ok, loop 142 ok and 1 failed (a_rejected_loop_guess_leaves_no_entry, a prover book test whose program has no `while true` and no `?? break`; fails-before not run, no HEAD binary at hand); test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: none
Found: none
Needs: none
Changelog: A `while true` left only by a `break` written as an expression (`let v = xs.first() ?? break`, a `match` arm `=> break`) counts as left: a `-> never` function is refused with NK1391 and a function with a result with NK1104, instead of an internal compiler error
Issue: fits I1-I13; the cause in the issue was right (a_jump_leaves saw only Stmt::Break)
Friction: none
Body: a_jump_leaves (check_state.nika) asks a_break_stands_in for each statement of the loop's own level: a Let, Expr, Assign or Return statement whose expressions, walked with child_exprs_of (which stops at blocks and lambdas), hold an Expr::Break. Blocks below are walked as before, so a `break` of an inner loop is bound to it (ADR-never-v1 D2, ADR-276 D6).
Files: crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/known/a_loop_left_by_a_coalesce_break_can_reach_its_end.nika tests/compiler/tests/known/a_loop_left_by_a_coalesce_break_can_reach_its_end.stderr tests/compiler/tests/a_loop_left_by_a_coalesce_break_can_reach_its_end.nika tests/compiler/tests/a_loop_left_by_a_coalesce_break_can_reach_its_end.stderr tests/compiler/tests/a_result_loop_left_by_a_coalesce_break_hands_back_nothing.nika tests/compiler/tests/a_result_loop_left_by_a_coalesce_break_hands_back_nothing.stderr tests/compiler/tests/an_inner_loops_coalesce_break_leaves_only_it.nika tests/compiler/tests/an_inner_loops_coalesce_break_leaves_only_it.stdout
Commit: A loop left only by `?? break` can reach its end: NK1391 / NK1104, not an internal error
Fixes: #3695
Reviewed: c1866df53427409b0cf6ae7f011ed27a65dc88a215ba89ef478da43148574a44
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
