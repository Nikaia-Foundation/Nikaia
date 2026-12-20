Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.nika tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.stdout tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.stderr
Commit: ADR-raw-sinks-1 D14: a binding of a guarded name joined after a clean part carries the guard's proof to the sink
Fixes: #2370
Changelog: `let kept = f"/r/{key}/x"` after `path::is_component(key)` (or `path::is_below`) is admitted at a path sink under `fs::Root::Anywhere` and as the program of `process::run`, as the joined text itself is (ADR-raw-sinks-1 D14); a guarded name read through `.clone()` is proved too.
Reviewed: 2f362b0fc659d09f1832834055a933b3c0e288783a04cf7661fba71f1c87c350
Pushed: local 3030e4f669d2e51bf48d32b49ef9d558e8b1c0ef
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
