Result: partial
Files: tests/compiler/tests/known/a_choice_of_functions_is_an_argument.nika tests/compiler/tests/known/a_choice_of_functions_is_an_argument.stdout tests/compiler/tests/known/a_choice_of_functions_is_bound_by_let.nika tests/compiler/tests/known/a_choice_of_functions_is_bound_by_let.stdout tests/compiler/tests/known/a_throwing_function_bound_by_let_fails_its_caller.nika tests/compiler/tests/known/a_throwing_function_bound_by_let_fails_its_caller.stdout tests/compiler/tests/a_function_of_a_string_fills_a_type_variable_slot.nika tests/compiler/tests/a_function_of_a_string_fills_a_type_variable_slot.stdout
Commit: Known defects of a chosen function value and a throwing one bound by let, and the test of a String function in a fn(T) slot
Body: The probe of #4913 passes since 5da47e2dda (a function named by its path is a value like one named by its bare name), so it gets its test only.
Fixes: #4913
Changelog: none
Gate: green
Reviewed: 793894a058b3acc94b0cbddf7e76be72c2617acccc6fdce8bbe656c305c2b0e7
Pushed: local c32d175f0b596e87bae9c77a8ad4d4609374bbc2
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
