Result: partial
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/check_walk.stdout tests/compiler/tests/check_walk_calc.nika tests/compiler/tests/check_walk_calc.stdout
Commit: `check --walk` shows what each type variable of a call was filled with (ADR-check-walk-v1 D3)
Body: Item 3 of the issue: by the receiver, by the arguments, and read off an `impl`; a variable filled with a type not known yet is no entry.
Part: #5022
Gate: green
Reviewed: f134cdf93d4a038eab7b4d097115febd6b7e22b323d844165be5985458882587
Pushed: local f44a350b6069ccb661f223f2fceb54310e8bbffe
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
