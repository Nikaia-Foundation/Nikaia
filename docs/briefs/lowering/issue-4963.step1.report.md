Result: done
Files: tests/compiler/tests/known/a_lambda_in_a_function_field_assigns_to_its_mut_number.nika tests/compiler/tests/known/a_lambda_in_a_function_field_assigns_to_its_mut_number.stdout tests/compiler/tests/a_lambda_in_a_function_field_assigns_to_its_mut_number.nika tests/compiler/tests/a_lambda_in_a_function_field_assigns_to_its_mut_number.stdout
Commit: tests: a lambda in a function field that assigns its `mut` number is a test like every other
Fixes: #4789
Body: "lowering: a kept lambda changes the value its function type lends it `mut`" fixed it; `nikaia test --known` finds it passing and no known defect names the issue any more.
Tests: a_lambda_in_a_function_field_assigns_to_its_mut_number ok, on $NIKAIA_OLD (HEAD) too.
Gate: green
Changelog: none
Reviewed: a8c0619d27a9516f77f8585ec7a7900d7de70b8925bbb1aa6db433844b5ea091
Pushed: local c8a776529cda4bd929a6d2d9de29dedc09ad777c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
