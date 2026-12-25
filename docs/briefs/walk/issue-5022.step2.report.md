Result: partial
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/check_walk.stdout tests/compiler/tests/check_walk_calc.nika tests/compiler/tests/check_walk_calc.stdout
Commit: `check --walk` shows how the branches of an `if` and the arms of a `match` meet (ADR-check-walk-v1 D3)
Body: Item 2 of the issue. A branch that jumps is `never`; an `if` without `else` has no branches to join.
Part: #5022
Gate: green
Reviewed: b845a8b0fdc5169f0cb3b6569f169a8a9b7a80c5b824059b68b99791ea8e9e27
Pushed: local e87923629e428dd93cdbbf05052693827b6ae0b8
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
