Result: done
Files: tests/compiler/tests/a_let_over_a_vec_field_handed_to_a_keeping_method_is_refused.nika tests/compiler/tests/a_let_over_a_vec_field_handed_to_a_keeping_method_is_refused.stderr tests/compiler/tests/a_vec_field_of_a_local_moves_into_a_keeping_method.nika tests/compiler/tests/a_vec_field_of_a_local_moves_into_a_keeping_method.stdout tests/compiler/tests/a_vec_field_of_a_local_moves_into_a_keeping_method.stderr
Commit: Tests for #1301: a let over a local's Vec field handed to a keeping method is NK1102, the field itself moves
Body: No compiler change: the commit "A let over a field or element of a local is a view for every type that moves" (the fix for #1997) already turned the issue's rustc error into NK1102 with a .clone() help, which ADR-views-v4 D5 calls for (`let n = config.name` is a view; taking the value out is written). The workaround in sv_sx_lemma was already removed by "solver: drop the copies of rows, forms and clauses it only reads" (it passes mult.sources directly, which moves the field). This commit pins both shapes: the issue's probe as a .stderr test (NK1102), and the same program handing m.a itself to Log::add, which prints 1.
Fixes: #1301
Tests: the two new programs pass with --both-settings on target/fast/nikaia built from HEAD; fails-before not done (the unfixed compiler predates the #1997 commit, no such binary here); pre-push green; packages/logic not run (its sv_simplex.nika is unchanged since the workaround's removal, which the driver's suite already ran)
Gate: green
Deviation: To build 2 asks for a .stdout of 1 for the probe as written; under ADR-views-v4 D5 that program is refused (NK1102), so it is pinned as a .stderr test, and the shape that prints 1 (the field handed directly, which moves it) is a second test with .stdout 1
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the probe no longer reaches rustc on develop; the #1997 commit made `let a = m.a` a view that check refuses with NK1102, and ADR-views-v4 D5 makes that binding a view on purpose, so "prints 1" in Done when contradicts the ADR; the sv_sx_lemma workaround was already gone
Friction: none
Disk freed: none (target/nikaia-project-tests absent, / has 21G free, no new cache entry over 100 MB)
Reviewed: 53a42fa005bca392c08b741b8df6b719ac0991881c161337ffb982148ce031db
Pushed: local 1188a9052dd2136652a4104cb94197bfbdb23c44
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
