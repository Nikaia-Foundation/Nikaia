Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_two_root_copy_checks_each_name_under_its_own_root.nika tests/compiler/tests/a_two_root_copy_checks_each_name_under_its_own_root.stdout tests/compiler/tests/a_two_root_copy_checks_each_name_under_its_own_root.stderr
Commit: The raw-sink check pairs each root of fs::copy_between with its own name (ADR-platform-layer-v1 D4, ADR-raw-sinks-1 D11)
Fixes: #2481
Changelog: The raw-sink check (`NK1308`) of `fs::copy_between` judges each name under its own root: an outside `from` under a clean `from_root` passes, an outside `to` is a write (`untrusted-paths-write`), and a root a function takes at `to_root` is judged where it is passed.
Reviewed: 7e77e36adfd3a908a0878ed859503695e0c131b699892f5a122e2cafed17e4e9
Pushed: local 1b22d2fd7ba336c7d3797c55c331816d5855e08e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
