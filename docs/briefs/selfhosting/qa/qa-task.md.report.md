Result: done
Files: tests/compiler/tests/a_catch_whose_every_arm_leaves_fits_an_open_number.nika
Commit: tests: the catch-leaves program spells its inclusive range `0..<k + 1`
Body: `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning` was red on the program 9d2eb41f11 added: its `for i in 0..k` meant the inclusive end. Same turns and output, spelled half-open.
Pushed: local ffe2b3196d64bce00f69831814089813ea4cdc94
Tests: range_spelling 6/6; a_catch_whose_every_arm_leaves 1/1 with --both-settings; nikaia fmt, cargo fmt, warnings green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 8cd808ba63fae218cdbdd06518e3c3fc002fe42606a68e82fe4d0540065991f4
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
