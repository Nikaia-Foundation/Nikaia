Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/declared.nika crates/nikaia-compiler/src/check_decls.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_keep_marks.nika crates/nikaia/src/check/mod.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/lowered/declared.rs crates/nikaia-compiler/src/lowered/check_decls.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_keep_marks.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_lambda_that_keeps_a_lent_code_parameter_is_refused.nika tests/compiler/tests/a_lambda_that_keeps_a_lent_code_parameter_is_refused.stderr tests/compiler/tests/a_function_type_that_writes_keep_lets_a_lambda_keep_code.nika tests/compiler/tests/a_function_type_that_writes_keep_lets_a_lambda_keep_code.stdout
Commit: A function type's keep column is checked: a lambda keeping a lent code parameter is refused (ADR-views-v5 D2)
Body: Ty::Fn's CodeNames carries a keeps column (from a written type's `keep`, a function's contract keeps); fits refuses a keeping function where the type lends that code parameter, and NK1102 notes and helps with the `keep` position (spoken_in now tells two equal-looking types apart). The checker records each lambda's lent code parameters (check_core_ops_lent_code, from closures and arguments); keep_marks_check runs the keep inference on the lambda's body, f-string holes included, and draws NK2302 with a help that writes the marked type. Rust plumbing: one argument (facts.lambda_lent_code) in the existing adapter crates/nikaia/src/check/mod.rs keep_marks. Lowering to &dyn Fn stays #1121.
Fixes: #2428
Tests: issue probe now NK2302 with help `fn(i64, keep fn() -> i64 sync) -> Box sync`; new a_lambda_that_keeps_a_lent_code_parameter_is_refused FAILED on the unfixed compiler (target/bins/9792110af496), ok now; a_function_type_that_writes_keep_lets_a_lambda_keep_code prints 2; --both-settings filters keep, lambda and the function-type/code tests (a_function_that_keeps_does_not_fit_..., a_function_type_lends_..., a_fn_value_that_takes_code_..., views_trait_impl_result_marks_each_parameter, a_list_literal_that_leaves_keeps_its_parameter) ok; lower-std fixpoint clean; clippy clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A lambda whose body keeps a code parameter its function type lends (no `keep` there) is refused with NK2302 and a help that writes the type with `keep`; a function that keeps no longer fits a function type that lends there (NK1102 names the parameter). ADR-views-v5 D2.
Issue: complete
Owner: none
Comment: none
Friction: `nikaia fmt` of the fast build reflows code HEAD holds in another form (check_core_ops 26, check_arguments 21, check_core_args 5, check_decls 4 hunks on untouched HEAD text, e.g. a one-line `args.iter().any(fn(arg) { ... })` split, `&&` continuation bodies dedented); I reverted the churn by hand so only my hunks are committed
Disk freed: none needed; target/nikaia-project-tests 1.6G, / 23G free of 252G, no new cache entry over 100 MB
Reviewed: 622289cb8d6dd63eaa46df49c9eeafb99535d776a06ab96214b82d046a74d5dd
Pushed: local 3eab192f6113a94933167192a03ded9f47d52986
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
