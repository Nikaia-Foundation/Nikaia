Result: done
Files: crates/nikaia-compiler/src/throws.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/throws.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs tests/compiler/tests/known/a_method_fails_with_what_its_function_parameter_throws.nika tests/compiler/tests/known/a_method_fails_with_what_its_function_parameter_throws.stdout tests/compiler/tests/a_method_fails_with_what_its_function_parameter_throws.nika tests/compiler/tests/a_method_fails_with_what_its_function_parameter_throws.stdout tests/compiler/tests/a_methods_ledger_entry_says_from_its_parameter_of_code.nika tests/compiler/tests/a_methods_ledger_entry_says_from_its_parameter_of_code.stdout tests/compiler/tests/a_dependencys_method_failure_is_caught_and_handed_on.nika tests/compiler/tests/a_dependencys_method_failure_is_caught_and_handed_on.stdout
Commit: throws: a method's parameter of code is a place, and its ledger says from(p)
Body: A method's parameter of code takes part in the inference as a free function's does (ADR-351 D1, D3, D4): `params_as_places` (throws.nika) makes it a place and keeps `from(p)` open where the method is `pub`, used as a value or answers a trait; the calls in check_core_call.nika and check_core_call_on.nika feed it and replace `from(p)` with what was passed, and the receiver counts as no argument. Before, such a method had an empty error set, and a failing function value panicked with `a function value failed outside its set`.
Fixes: #3835
Changelog: A method that runs code it is given fails with what that code throws, so its caller's `catch` takes the error by type
Tests: the three programs above in both settings; `nikaia test --filter` catch, throw, fail, caught, trait_, method, error_, handler, function_value, from_p, ledger green; lock 97 of 98, the red one (a_locked_build_with_missing_entries_searches_nothing) is red on the base commit a417bccbca too
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Owner: none
Friction: the run hit the 150 minute limit during its last checks; the supervisor finished and committed it
Pushed: local 564a714eedfdce7d5d4ca6772a53dfeb6d423e28
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
