Result: done
Files: tests/compiler/tests/a_choice_viewing_a_temporary_is_refused.nika
Commit: The refusal test of a choice viewing a temporary writes its exclusive range as `..<`
Body: `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning` found a bare `for i in 1..n` in the test added by 62e2cb6280; it is `1..<n` now, the refusals are unchanged.
Pushed: local 684e835bf120457e967c15cefa7204c0880fab28
Tests: it range_spelling:: 6 passed (red before in the driver's short checks); nikaia test --filter a_choice_viewing_a_temporary passed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none (test cache 2.4G, 37G free)
Reviewed: 3fa65a360369780ef3567ee7632aeecc06e98bbfd838d2aa17f880057cecd412
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
