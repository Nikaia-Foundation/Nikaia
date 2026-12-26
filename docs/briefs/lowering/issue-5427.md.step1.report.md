Result: partial
Files: tests/compiler/tests/known/a_lambda_a_function_ends_in_is_kept.nika tests/compiler/tests/known/a_lambda_a_function_ends_in_is_kept.stdout tests/compiler/tests/known/a_lambda_a_function_ends_in_that_can_fail_is_refused.nika tests/compiler/tests/known/a_lambda_a_function_ends_in_that_can_fail_is_refused.stderr tests/compiler/tests/known/code_that_does_less_fits_a_type_that_allows_more.nika tests/compiler/tests/known/code_that_does_less_fits_a_type_that_allows_more.stdout 
Commit: Known defects: code that does less does not fit a type that allows more, and a lambda a function ends in is not kept
Body: Each fails on 31df0d3530: NK1343 for a function value that cannot fail (or never pauses) handed where its type allows it (ADR-277 D7), NK1343 for a lambda or a named function a function ends in, NK2605 at the function for such a lambda that can fail, where a `return` gives NK1102.
Part: #5427
Gate: green
Changelog: none
Reviewed: 68ea80ea5a91b7d1d3c30388b3ca120df069a42d4c2e03f049ca4d4d9a3ef087
Pushed: local 0085db9e59f96053856faecd814dc82ec8b66007
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
