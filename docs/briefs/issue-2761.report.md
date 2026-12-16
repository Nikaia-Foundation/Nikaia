Result: done
Gate: green
Tests: new tests/compiler/tests/a_pub_function_failing_in_two_errors_draws_no_rustc_warning.nika (.stdout `built`, empty .stderr), --both-settings ok; it passes on a6c7fe311 too: the issue was already fixed there, the sum is written `pub enum __NikaiaThrows_io_IoError__process_Exit` (emit_sums.nika's `sum_published`, #3007), and a_pub_parameter_at_a_raw_sink_is_from_outside.stderr already held no `more private` line; grep of every .stderr under tests/, packages/, examples/ for `more private than` finds none; --filter throws 32 ok, error 50, pub 40, task 165, spawn 5, contains 11, list 356, text 352, view 414; test --std --filter grammar_ 21 ok; cargo fmt, clippy -D warnings, pre-push green
Deviation: no compiler change: the probe already ran clean on a6c7fe311, so this commit adds only the pinning test, and it cannot fail before
Found: none
Needs: none
Changelog: none (already fixed by the published error sum of #3007; a test now pins that a pub function failing in two errors draws no rustc warning)
Issue: wrong I7: the cause named (emit_sums.nika:194's condition) no longer holds; `sum_published(members)` makes the sum `pub` when a public function fails with it
Friction: none
Body: Test only. A `pub fn` whose throws are `io::IoError` and `process::Exit` fails with one generated sum (ADR-280 D15); its empty .stderr pins that rustc's private_interfaces warning stays away.
Files: tests/compiler/tests/a_pub_function_failing_in_two_errors_draws_no_rustc_warning.nika tests/compiler/tests/a_pub_function_failing_in_two_errors_draws_no_rustc_warning.stdout tests/compiler/tests/a_pub_function_failing_in_two_errors_draws_no_rustc_warning.stderr
Commit: A pub function failing in two errors draws no rustc warning on its error sum, pinned by a test
Fixes: #2761
Reviewed: 30c9d3270ac11c2b4c9c526518a4a0d5702c70f6edf9560ecbffc736312fedc5
Pushed: local d73e7e6cec9c7e881d4437927ec901264c9dae40
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
