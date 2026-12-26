Result: partial
Files: tests/compiler/tests/known/a_kept_lambda_copies_a_mut_number_parameter.nika tests/compiler/tests/known/a_kept_lambda_copies_a_mut_number_parameter.stdout tests/compiler/tests/known/a_kept_lambda_takes_no_borrowed_self_that_does_not_copy.nika tests/compiler/tests/known/a_kept_lambda_takes_no_borrowed_self_that_does_not_copy.stderr tests/compiler/tests/known/a_kept_lambda_takes_no_mut_parameter_that_does_not_copy.nika tests/compiler/tests/known/a_kept_lambda_takes_no_mut_parameter_that_does_not_copy.stderr 
Commit: Known defects: a kept lambda that reads a `mut` parameter or a borrowed `self` is NK1343
Body: A kept lambda or a detached task takes what it reads (Part I 5.4): a number `mut` parameter as a copy (expected `5 2` for the issue's probe, NK1343 today), and one that does not copy, or a borrowed `self`, not at all (expected NK1131, NK1343 today).
Part: #5135
Gate: green
Reviewed: c845ec3d78498989517672b371dce00761650c8579877c5e3ce3cbd24e46d614
Pushed: local 643673c22c688af83350fbb022a47fb4ed1900cf
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
