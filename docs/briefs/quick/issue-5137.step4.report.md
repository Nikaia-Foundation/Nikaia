Result: done
Files: crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_references.rs tests/compiler/tests/a_lambda_that_may_pause_hands_on_a_mut_parameter_and_reads_it.nika tests/compiler/tests/a_lambda_that_may_pause_hands_on_a_mut_parameter_and_reads_it.stdout tests/compiler/tests/a_task_hands_on_no_mut_parameter.nika tests/compiler/tests/a_task_hands_on_no_mut_parameter.stderr
Commit: A `mut` parameter handed on as `mut` is noted as changed
Body: `lent_to_a_mut_parameter` (check_references.nika) returned for a `mut` parameter or a `mut self` before the change was noted, as it is for a `let mut`. So `async grow(s)` ran where the same task on a `let mut` is NK2107 (ADR-async-v7 D7), and a lambda that may pause and only hands the parameter on, then reads it, was still NK1343. No Rust written by hand.
Changelog: A task that hands a `mut` parameter or `mut self` of the function around it to a `mut` parameter is refused with NK2107, as one that assigns it is.
Part: #5137
Reviewed: 315711dd7e27f144270b61d8338764a51dbc7841ffc7b9741e93af98001f1b2c
Pushed: local c6c8570ece4b9b768dea92caf08076ebbbdcc2f3
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
