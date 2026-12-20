Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/an_argument_of_process_run_is_a_raw_sink.nika tests/compiler/tests/an_argument_of_process_run_is_a_raw_sink.stdout
Commit: A copy checked by process::is_operand where it is bound proves an argument of process::run (ADR-raw-sinks-1 D18)
Body: `let dir = name.clone()` guarded by `process::is_operand(dir)` was followed back to its start `name.clone()` before the guard was asked; the guard on the bound name is now asked first, for a direct argument, a list literal and a push.
Part: #2694
Tests: an_argument_of_process_run_is_a_raw_sink passes --both-settings
Reviewed: e94d127a0d5e5e54cb61d9d5cfe860f20c5e425025ee3953310d9a65b37f02f8
Pushed: local d66fd4ff09f5326e7585b0f494952c4661080bed
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
