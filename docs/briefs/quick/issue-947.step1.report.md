Result: partial
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/grammar_types.rs tests/compiler/tests/get_or_return_compared_over_literals.nika tests/compiler/tests/get_or_return_compared_over_literals.stdout
Commit: A get past a jump over a list of untyped literals hands back the element, compared or bound
Part: #947
Gate: green
Changelog: Fixed: `let x = xs.get(k) ?? return false` over a list of number literals nothing types (`[1, 2]`, `[1.5, 2.5]`, a `Vec()` filled by `push(1)`) binds the number; it ended in an internal compiler error (NK1343).
Reviewed: daae40a4240bddb66ac518803ae33e56b5fb0bb0dbcf7d074474b9bf80716fee
Pushed: local c42ae04797716977982a997cefe63e71f5bc4bbf
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
