Result: done
Files: crates/nikaia-compiler/src/emit_walk.nika crates/nikaia-compiler/src/lowered/emit_walk.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_failing_call_in_a_named_argument_breaks_out_to_its_catch.nika tests/compiler/tests/a_failing_call_in_a_named_argument_breaks_out_to_its_catch.stdout
Commit: A failing call in a named argument breaks out to the catch around the call
Body: visited_in_expr skipped the named arguments of Call, MethodCall and SafeMethod, so emit_catch_nests_a_failure missed a throwing call after the `;` and the lowered call took its Result as the value (NK1343); found building #3671 (`env: project_drive_cargo_vars(...)`).
Part: #3671
Changelog: Fixed: a call that can fail in a named argument (`f(x; by: g())`, `p.m(by: g())`) under `catch` no longer ends in an internal compiler error.
Tests: new a_failing_call_in_a_named_argument_breaks_out_to_its_catch (NK1343 at all four sites on the unfixed compiler, ok with --both-settings now); --filter catch 70 ok, --filter option 112 ok; lower-std fixpoint
Gate: green
Reviewed: 6198460691737d480ab59663d2ad4f8ff26cea2de62ad483a4b807c6d726ffa2
Pushed: local 9e2f491785b3a73ebcb32f96ea6eab3b3dc76286
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
