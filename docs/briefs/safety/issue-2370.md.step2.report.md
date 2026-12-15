Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.nika tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.stderr
Commit: ADR-raw-sinks-1 D14: a guarded name leading a joined path under fs::Root::Anywhere stays NK1308
Part: #2370
Changelog: `fs::exists(f"{key}/x", fs::Root::Anywhere)` after `path::is_component(key)` is NK1308 again: the guard admits the name under `Anywhere` only with a clean part before it (ADR-raw-sinks-1 D14), as for the program of `process::run`.
Reviewed: a8b2ed3ec972fc2ac5d2f0593711abc826984b6935dd3f41487b5e4f6d7d9006
Pushed: local 61991de555663abd0ecf51fa3c249f52e4a4ea20
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
