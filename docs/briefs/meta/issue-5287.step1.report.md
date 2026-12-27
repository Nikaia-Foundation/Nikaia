Result: done
Files: tests/compiler/tests/a_lambda_bound_by_a_let_is_handed_to_a_run_parameter.nika tests/compiler/tests/a_lambda_bound_by_a_let_is_handed_to_a_run_parameter.stdout tests/compiler/tests/known/a_kept_function_that_may_pause_is_mapped.nika tests/compiler/tests/known/a_kept_function_that_may_pause_is_mapped.stdout tests/compiler/tests/known/a_kept_function_that_may_throw_is_mapped.nika tests/compiler/tests/known/a_kept_function_that_may_throw_is_mapped.stdout tests/compiler/tests/known/a_run_parameter_bound_by_a_let_is_still_run.nika tests/compiler/tests/known/a_run_parameter_bound_by_a_let_is_still_run.stdout
Commit: Bound function values: a test for a lambda called and handed on, three known defects
Body: #5287's probe prints 4 and 2 on this tree: 16f25b6267 (the fix for #3762) awaits a lambda of a `let` that is lowered as an `async` closure where it is called by name. The known defects are #5289, #5290 and #5291, each seen to fail with NK1343.
Fixes: #5287
Tests: the new test green in both settings and with `--checks` at `keep`; the three known defects fail
Gate: green
Changelog: none
Reviewed: 2b8e1600843cf981b9c7465f0577176b0b84e5ec16e68dc4ebfc78710ab914f7
Pushed: local 21452980c3b629463c89d76edeeba8dce936e625
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
