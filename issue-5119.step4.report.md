Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/emit_core_types.nika crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/emit_core_types.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_to_a_method.nika tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_to_a_method.stdout tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_where_code_may_fail.nika tests/compiler/tests/a_lambda_bound_to_a_name_is_handed_where_code_may_fail.stdout tests/compiler/tests/a_lambda_bound_to_a_name_is_not_typed_by_a_hidden_name.nika tests/compiler/tests/a_lambda_bound_to_a_name_is_not_typed_by_a_hidden_name.stdout tests/compiler/tests/a_lambda_bound_to_a_name_takes_code.nika tests/compiler/tests/a_lambda_bound_to_a_name_takes_code.stdout 
Commit: A lambda bound to a name takes its types from the method or type parameter it is handed to
Part: #5119
Tests: green
Gate: green
Changelog: A lambda bound to a name is typed by the method it is handed to | A lambda bound by `let` may be handed to a method, to a parameter whose code may fail, to one written with a type parameter, and may itself take code; rustc no longer refuses it (NK1343). A name bound again in between is not mistaken for it.
Pushed: local 44a1a8d0c0c0ce4c27190fbb5cd8bd7c0d868360
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
