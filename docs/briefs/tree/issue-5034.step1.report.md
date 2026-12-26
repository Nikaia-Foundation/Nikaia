Result: partial
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_types.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_out.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_types.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_out.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_method_named_push_leaves_a_lists_push_alone.nika tests/compiler/tests/a_method_named_push_leaves_a_lists_push_alone.stderr tests/compiler/tests/a_method_named_push_leaves_a_lists_push_alone.stdout tests/compiler/tests/a_mut_parameter_with_two_views_calls_its_own_method.nika tests/compiler/tests/a_mut_parameter_with_two_views_calls_its_own_method.stderr tests/compiler/tests/a_mut_parameter_with_two_views_calls_its_own_method.stdout tests/compiler/tests/an_optional_argument_bound_before_its_call_is_lent.nika tests/compiler/tests/an_optional_argument_bound_before_its_call_is_lent.stderr tests/compiler/tests/an_optional_argument_bound_before_its_call_is_lent.stdout 
Commit: Three lowering defects a walk over the syntax tree met
Body: A `mut` parameter of a type with several views is written over one lifetime, `&mut Walk<'w0, 'w0>`, in functions and in function types: the type's methods are, and rustc refused to call them (NK1343). A value lent inside an option and bound before its call is bound as itself and put into the option at the call, where the parameter's type makes `Some(&text)` an option of a `&str`. A method `push` of the program that takes both kinds of text no longer changes how the file writes `Vec::push`: the call's resolved method is asked, not its bare name.
Part: #5034
Changelog: none
Reviewed: 06e5e7232fc0a46e0762b46c26290da869ba912c7b8956b57aa1fdf913adaf29
Pushed: local 81467bdd69d7bdcf46a0fbec0baaf74443f650be
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
