Result: done
Files: tests/compiler/tests/instant_difference_takes_duration_methods.nika tests/compiler/tests/instant_difference_takes_duration_methods.stdout
Commit: An instant difference takes a Duration method directly: pin it with a test
Body: The Found's probe already prints 1000000000 on develop (35f237930); fixed by "An instant minus an instant is a duration: a library operator's result comes from its ledger entry" (52d34a28e, Fixes #3640), which built the supervisor's `"- time::Instant -> time::Duration"` ledger spelling read in check_arith.nika arith_library_result. The new test pins the issue's exact shape, `(b - a).in_nanos() >= 1000000000`, beside #3640's an_instant_minus_an_instant_is_a_duration (which types through `let`).
Fixes: #3643
Tests: instant_difference_takes_duration_methods passes --both-settings on $NIKAIA_OLD (35f237930); fails-before not run: no saved binary predates 52d34a28e and the fix is already on develop
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (cache 1.3G, 24G free)
Reviewed: cdaccdb87b3b4bde8cd8c2774fcbcd8e75dc5a7f4c6081f64913ea77d05eed1c
Pushed: local 4806fb2174d64c55b7dd5c8205fbc532947966ee
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
