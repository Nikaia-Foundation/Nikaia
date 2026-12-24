Result: done
Files: tests/compiler/tests/grammar_a_cut_failure_wins_over_a_farther_try.nika tests/compiler/tests/grammar_a_cut_failure_wins_over_a_farther_try.stdout
Commit: tests: a cut's failure wins over a farther try before it, behind a key, in a list and after another cut
Body: The runtime does this since winnow-grammar's cut stash (its cut_error_wins_test, stream included), which the pin holds; this is the test #1413 asked for on Nikaia's side. #1413's yaml probe `k: !e!foo x` reports 1:10 with the guard's message on this pin, as do `- !e!foo x` (1:9), `--- !e!foo x` (1:11) and `!e!foo x` (1:7).
Fixes: #1413
Tests: nikaia test --both-settings --filter grammar_a_cut_failure_wins (tests/compiler) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: d685c1f826c3d1d040d900cd825acbe2e3f881c4d4d16aa185d8048d537af139
Pushed: local b000548d54e5ba4993c666dbda7ab0385fff2d9b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
