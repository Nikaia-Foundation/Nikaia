Result: done
Files: crates/nikaia-compiler/src/calls.nika crates/nikaia-compiler/src/comptime_tree.nika crates/nikaia-compiler/src/sync.nika crates/nikaia-compiler/src/touch.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/calls.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs crates/nikaia-compiler/src/lowered/sync.rs crates/nikaia-compiler/src/lowered/touch.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_supervised_value_is_rebuilt_until_its_policy_gives_up.nika tests/compiler/tests/a_supervised_value_is_rebuilt_until_its_policy_gives_up.stderr tests/compiler/tests/a_supervised_value_is_rebuilt_until_its_policy_gives_up.stdout tests/compiler/tests/poison_a_poisoned_value_refuses_get_and_set.stderr tests/compiler/tests/a_code_parameter_named_panic_is_code.nika tests/compiler/tests/a_code_parameter_named_panic_is_code.stdout tests/compiler/tests/a_comptime_run_that_panics_is_refused_in_its_words.nika tests/compiler/tests/a_comptime_run_that_panics_is_refused_in_its_words.stderr tests/compiler/tests/a_comptime_runs_a_function_that_may_panic.nika tests/compiler/tests/a_comptime_runs_a_function_that_may_panic.stdout tests/compiler/tests/a_sync_function_runs_a_pausing_code_parameter_named_panic.nika tests/compiler/tests/a_sync_function_runs_a_pausing_code_parameter_named_panic.stderr 
Commit: A build-time run may call a function that may panic
Body: `a_stop` (calls.nika) is the one rule for `panic`, used by sync.nika and touch.nika; it now leaves out a code parameter or local named `panic`, which was NK1343 when it may pause. The turn function of a reflected field returns its value and panics after the loop instead of filling a list. Since `panic` no longer makes a touch set unknown, tasks that call a panicking function are checked: NK2127 goes away and a real meeting is NK2104 (Part I 8.2). a_supervised_value_is_rebuilt_until_its_policy_gives_up read a lock beside the task writing it and now waits for that task first (two lines added to its output, two `(0)` moved there); poison_a_poisoned_value_refuses_get_and_set only loses the warning. The bracket-call fix is the commit before this one, report issue-1108.md.step1.report.md.
Fixes: #1108
Tests: ok on the final binary: the 5 new programs, a_comptime (30), reflected (4), walk (100), panic (16) and the two changed programs at both settings; tests/language 404; `it` comptime, build_time, touch_sets, sync, reflection, attributes, option_defaults, blocks_in_expressions 204, then specification, assert, cleanup_points, sockets, reflection 42; clippy, lower-std fixpoint, pre-push. All 5 new programs fail on HEAD e825391c67 (NK1152 or NK1343). Step 1 was lowered alone in a worktree (same lowered files) but not built or tested alone.
Gate: green
Deviation: a field of "" (every turn) still fills a list, since it hands back all turns' values
Found: none
Needs: none
Changelog: A `comptime` may call a `sync` function that may `panic()`; a run that panics is refused with NK1244 in the panic's words. A task that calls a function that may panic is now checked against what runs beside it (NK2104) instead of warned about (NK2127). `show[C]()` of a function that walks `T::fields` hands on its failure and waits for its pause; a failure in statement position was dropped before
Issue: complete
Friction: none
Disk freed: 0; target/nikaia-project-tests 1.9G, 42G free, one new cache entry over 100 MB (build-time/4f5e82b2, 413 MB)
Reviewed: e7404e1fca8d1828fb8ec10ffbaa98d220bd50bb3c48163dbc1d2ba503f65d91
Pushed: local 40a9189034d7925ef0746b58b6053b450fe51692
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
Supervisor: 2026-12-24: auto-accepted (Result/Deviation as written)
