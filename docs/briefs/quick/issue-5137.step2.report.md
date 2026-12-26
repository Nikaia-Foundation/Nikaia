Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_lambda_that_may_pause_reads_the_mut_text_parameter_it_changes.nika tests/compiler/tests/a_lambda_that_may_pause_reads_the_mut_text_parameter_it_changes.stdout tests/compiler/tests/known/a_lambda_that_may_pause_reads_the_mut_text_parameter_it_changes.nika tests/compiler/tests/known/a_lambda_that_may_pause_reads_the_mut_text_parameter_it_changes.stdout
Commit: A lambda that may pause borrows the `mut` parameter it changes again in its body
Body: Traced: any bare read of the parameter in the lambda, not the f-string's hole alone (a comparison, an argument, `.clone()`), captured the parameter's `&mut` itself in the `async` closure, and the future of a call may not borrow that out of an `FnMut` closure. The checker records the `mut` parameters such a lambda changes (`reborrowed_captures`, check_core_args.nika), and both places that write an `async` closure (`emit_arg_future`, `emit_core_flow`'s for `std` entries as `sort_by_key`) open its body with `let s = &mut *s;`. No Rust written by hand.
Changelog: A lambda that may pause can read the text or list `mut` parameter it changes, in an f-string, a comparison or an argument; it was an internal compiler error.
Fixes: #5137
Reviewed: e7770219eba7211f399f9f0f4f22abfb243d91b4e60a0c6a923eb715835fdaad
Pushed: local 36d0e7bc284371fb324b08819fed3d811a2f64c4
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
