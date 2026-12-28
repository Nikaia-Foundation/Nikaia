Result: partial
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/emit_function_body.nika crates/nikaia-compiler/src/emit_kinds.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/emit_sums.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_function_body.rs crates/nikaia-compiler/src/lowered/emit_kinds.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/emit_sums.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_throw_in_a_lambda_handed_to_a_step.nika tests/compiler/tests/a_throw_in_a_lambda_handed_to_a_step.stdout tests/compiler/tests/known/a_throw_in_a_lambda_handed_to_a_step.nika tests/compiler/tests/known/a_throw_in_a_lambda_handed_to_a_step.stdout
Commit: emit: a throw in a lambda handed to a step fails in the lambda's own channel, with its site
Body: `emit_core_throw` asked the set of the enclosing function, which a lambda's scope does not name, so it raised the box where the lambda's `Result` names its error or a sum. `EmitScope` now carries the lambda's own set (`fails_with`), read by `set_in` and `sum_in`. A lambda's scope also keeps the origin of the function it is written in, so `error.full()` no longer prints an empty `raised at`.
Part: #3846
Tests: the new test fails on the unfixed compiler (NK1343) and passes now
Gate: green
Changelog: A `throw` written in a lambda handed to `map`, `filter` or `for_each` compiles and fails the walk with that error, and an error thrown in a lambda names the function it was raised in
Reviewed: fcabf528ef368f7ec7c07117a5447756db179cb22916221380e25c8004061584
Pushed: local da67f8f52bd333f4718896ae636a7aa12ee0112e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
