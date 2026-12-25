Result: done
Files: crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_types.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lambda_bound_to_a_name_is_handed_on_with_its_views.nika tests/compiler/tests/known/a_lambda_bound_to_a_name_is_handed_on_with_its_views.stdout tests/compiler/tests/known/a_lambda_bound_to_a_name_is_handed_to_a_ref_parameter.nika tests/compiler/tests/known/a_lambda_bound_to_a_name_is_handed_to_a_ref_parameter.stdout tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_on_with_its_views.nika tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_on_with_its_views.stdout tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_to_a_ref_parameter.nika tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_to_a_ref_parameter.stdout tests/compiler/tests/a_lambda_bound_to_a_name_reads_each_kind_of_view.nika tests/compiler/tests/a_lambda_bound_to_a_name_reads_each_kind_of_view.stdout
Commit: A lambda bound to a name is written with the views its parameters take
Fixes: #5119, #4704
Pushed: local 7a3084804ef31b86212b98f180654cb9c6fa62dd
Tests: green
Gate: green
Changelog: A lambda bound to a name is handed on with its views | A lambda bound by `let` and handed to a `fn(ref ..)` parameter, or kept in a field, is written with the types of the `fn` type it is handed to, its views, tuples and lists among them; rustc no longer refuses it (NK1343).
Reviewed: 6849d0624b7404362283c787b15d49726ba5d4f735608535de230a4c436ffc7b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
