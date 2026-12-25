Result: done
Files: tests/compiler/tests/a_let_mut_past_a_block_that_jumps_changes_the_place.nika
Commit: tests: an exclusive head in the past-a-jumping-block test, so the range-spelling guard passes
Body: The test added by bd65577726 wrote `for i in k..1`; `k..<2` runs the same turns and passes range_spelling.
Pushed: local 9164b174eb417ecceb2900df44795e2c02b07c65
Tests: range_spelling:: 6 passed; the program passes with --both-settings
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (test cache 4.9G, 22G available)
Reviewed: 255e633ccec456bc65c3bbe870c838cb7ad397958c9ab61eb23c85d48b8f701c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
