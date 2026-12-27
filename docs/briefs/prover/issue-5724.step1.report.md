Result: partial
Files: tests/compiler/tests/known/a_handle_handed_on_while_a_kept_lambda_reads_it_is_duplicated.nika tests/compiler/tests/known/a_handle_handed_on_while_a_kept_lambda_reads_it_is_duplicated.stdout tests/compiler/tests/known/a_value_handed_over_while_a_kept_lambda_reads_it_is_refused.nika tests/compiler/tests/known/a_value_handed_over_while_a_kept_lambda_reads_it_is_refused.stderr
Commit: Known defect: a value moved away while a kept lambda still reads it
Part: #5724
Tests: both programs fail on f0235ed31d (NK1343, `cannot move out of held because it is borrowed`)
Gate: green
Changelog: none
Reviewed: 206e4152e07721e917a63f968480667876a5c4d34904d62f534e92439a6086c4
Pushed: local 1b8987b0fac297385fd7769d5e450dbd1acddee5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuncSFJP7sWdeUEALv
