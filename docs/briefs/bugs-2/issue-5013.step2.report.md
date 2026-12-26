Result: partial
Files: crates/nikaia-compiler/src/build_eval.nika crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/build_eval.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/build_eval_host.rs crates/nikaia/src/check/host.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/grammar_run.rs tests/compiler/tests/a_build_time_run_leaves_out_a_computed_default.nika tests/compiler/tests/known/a_build_time_run_leaves_out_a_computed_default.nika tests/compiler/tests/a_build_time_run_leaves_out_a_computed_default.stdout tests/compiler/tests/known/a_build_time_run_leaves_out_a_computed_default.stdout tests/compiler/tests/a_grammar_call_is_the_default_of_an_option_or_a_field.nika tests/compiler/tests/known/a_grammar_call_is_the_default_of_an_option_or_a_field.nika tests/compiler/tests/a_grammar_call_is_the_default_of_an_option_or_a_field.stdout tests/compiler/tests/known/a_grammar_call_is_the_default_of_an_option_or_a_field.stdout
Commit: A grammar call is an option's or a field's default; a default may leave out another
Body: A grammar's driver infers its file again, which computed the same default again, without end (the stack overflow): it now compiles no default, as every other build-time run (ADR-option-default-v1 D1, #468), and computed_literal folds only where a build has a build-time directory. What such a run leaves out it reads as recorded, which now holds a struct's fields, the defaults of the same ledger already computed (asked again until a round adds none, so their order does not matter) and those of a dependency. Before, a default that leaves out another computed one was a panic in the program, `unreachable!("a default not computed yet")`, whenever the user cache did not hold its value.
Part: #5013
Gate: green
Reviewed: ab4dcf5ee8c79271f970f4bf1d5c427f8a2aad7750d6b492baadfab6f743ff7b
Pushed: local c9a67b1da28fd7ce2a7c734eeb1a71473320cf3d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
