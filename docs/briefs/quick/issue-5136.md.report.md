Result: done
Files: tests/compiler/tests/a_returned_lambda_takes_no_mut_list_parameter.nika tests/compiler/tests/a_returned_lambda_takes_no_mut_list_parameter.stderr
Commit: Test: a returned lambda takes no `mut` list parameter
Body: The probe already passes on `develop`: "A kept lambda copies a `mut` parameter it reads, and is refused one that does not copy" (cf95453af6, the fix for #5135) made it NK1131, in `takes_of_a_lambda` (check_lambdas.nika), as suspected. This adds only the test that pins it: the issue's probe, the lambda returned bare, and one that reads a field of a `mut` parameter. Both ways out the help names (a copy before, `keep v`) were run and work.
Fixes: #5136
Tests: the new test passes with `nikaia test --both-settings`; the same program run on a binary from before the fix (target/bins/54c014cf64a3) gives NK1343 at all three places; pre-push green. No compiler source changed, so no build, `lower-std` or clippy run.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: `nikaia test --bless` on a new refusal test with no `.stderr` file beside it reports FAILED and writes nothing; an empty `.stderr` has to be created first.
Disk freed: none (target/nikaia-project-tests 187M; / 17G free; no new cache entry over 100 MB)
Reviewed: 923cd8adc2f7c325445ce519cd136340b3fd74a54a20aba9cdffbc19f0518112
Pushed: local 8babaea909849cda0a7a83838270f424f915178b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
