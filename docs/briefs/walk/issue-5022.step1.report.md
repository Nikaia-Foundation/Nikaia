Result: partial
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_steps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_steps.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/check_walk.stdout tests/compiler/tests/check_walk_calc.nika tests/compiler/tests/check_walk_calc.stdout
Commit: `check --walk` shows each operator, field and text it worked out (ADR-check-walk-v1 D3)
Body: Item 1 of the issue. A step's `calc` holds entries, each with `after`; what is worked out between two statements belongs to the value just left.
Part: #5022
Gate: green
Reviewed: 52123e03cc4506334fd421856c53d52719f8cb01e0434eff642247aae3b30e70
Pushed: local dda2e7438cee9a5c99d9d2d0682aa33fcc3d1b10
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
