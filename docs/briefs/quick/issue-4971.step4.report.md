Result: done
Files: crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_lambdas.nika crates/nikaia-compiler/src/emit_exprs.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_lambdas.rs crates/nikaia-compiler/src/lowered/emit_exprs.rs tests/compiler/tests/a_lambda_reads_and_changes_a_mut_parameter.nika tests/compiler/tests/a_lambda_reads_and_changes_a_mut_parameter.stdout tests/compiler/tests/known/a_lambda_reads_and_changes_a_mut_parameter.nika tests/compiler/tests/known/a_lambda_reads_and_changes_a_mut_parameter.stdout
Commit: A lambda reads and changes a `mut` parameter through its reference
Body: `changes_in_place` and `copied_in_place` (emit_exprs.nika) decide by the binding the checker resolved, which is the same inside a lambda; the function's contract, which a lambda's scope does not name, is asked only where the checker resolved nothing. A lazy step's lambda borrows a `mut` parameter as it does a `let mut` (`a_lambda_a_step_moves`, check_lambdas.nika) instead of moving its reference. No Rust written by hand.
Changelog: A lambda that runs where it stands, or in a `map` or `filter` step, may read and change a `mut` parameter of the function around it; it was an internal compiler error.
Fixes: #4971
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
