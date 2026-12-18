Result: done
Files: tests/compiler/tests/many_lists_grown_together_keep_their_length_rules_through_a_recursive_method.nika tests/compiler/tests/many_lists_grown_together_keep_their_length_rules_through_a_recursive_method.stdout tests/compiler/tests/many_lists_grown_together_keep_their_length_rules_through_a_recursive_method.bounds
Commit: tests: many lists one method grows keep their length rules through a recursive method (pins the fix for #2786)
Body: The Found's probe passes on HEAD 1519cab14: `target/fast/nikaia check --asserts packages/logic/src/main.nika` prints `found  SvSimplex: bound_at.len() == upper.len()` and `found` for lower, touched, row_of, var_col (ADR-prover-found-facts-v1 D4 expects found). The issue was filed from 15d7f8848, which predates the fix, "bounds rules: check the found rules in batches under the fact cap and keep their facts past it (ADR-369 D4)" (Fixes #2786). Cause, traced in that commit: all 1414 candidates were checked at once, so the 256-fact cap evicted their facts at the exits of check/feasible/form_var. The new test pins the issue's shape: 11 lists grown together in one method, and a recursive `check` with several exits; 144 rules are found and 25 of 25 indexes are proved. `values` is not in it now: since "logic: the simplex hands the tableau back to i64 once every row and value fits again", `big_leave` reassigns it whole (`self.values = values`, sv_simplex.nika:1820), so it is no rule candidate. That is because the code changed, not a defect.
Fixes: #3270
Tests: new test passes with target/fast/nikaia test --both-settings --project tests/compiler --filter many_lists_grown_together; fails-before not run: the fix landed earlier and no binary from before it is cached; turning `rules_batch` off in the lowered file would undo only part of it; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: 0 (target/nikaia-project-tests 2.0G, / 6.0G free, no new entry over 100 MB)
Reviewed: 05d4d874213db1ac7e63907519873170bedb8b59fb6c7a6d50d505ad704137d6
Pushed: local 688cf6366d593f5038e497e63de8f8f1a5f3432b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
