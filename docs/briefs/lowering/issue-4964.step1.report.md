Result: done
Files: crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_expr.rs tests/compiler/tests/a_lambda_hands_its_mut_parameter_on.nika tests/compiler/tests/a_lambda_hands_its_mut_parameter_on.stdout tests/compiler/tests/a_lambda_hands_its_mut_text_parameter_on.nika tests/compiler/tests/a_lambda_hands_its_mut_text_parameter_on.stdout
Commit: lowering: a lambda's `mut` parameter handed to a `mut` parameter goes on as the address it is
Fixes: #4964
Gate: green
Changelog: A lambda passed for a `fn(mut T)` parameter may hand its `mut` parameter on to a function, a method or other code that takes it `mut`.
Reviewed: b82cf5d40ca3a89fd55e75dab0964b930039e08e1839386fdc21eb3aadb64250
Pushed: local 8c9d680b0e6f1d01e287ad364219aebe1d3e727d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
