Result: done
Files: tests/compiler/tests/a_failing_cleanup_built_in_the_push_into_an_empty_list_is_nk2605.nika tests/compiler/tests/a_failing_cleanup_built_in_the_push_into_an_empty_list_is_nk2605.stderr
Commit: Pin NK2605 for a failing-cleanup value built in the push into an empty list
Body: The issue's probe (`fn f(name: String) { let mut all: Vec[Res] = []; all.push(Res { name: name }) }`, and the `Vec()` form) already gives NK2605 for `all` on develop 31df1eff9; on the driver's binary 94719a296862 (after the #2877 fix, before 2b2bffe26) `nikaia check` printed `Checked`, exit 0. Fixed by "A value with a failing cleanup handed on into a list is no longer NK2605; the list holding it answers for the cleanup" (2b2bffe26, under #3048), whose test pushes through a `let`; the new test pins the literal pushed in place (ADR-297 D2, D4).
Fixes: #3049
Pushed: local a5a34ace0489415a48aebae3637f5704c0d40600
Tests: new test green with --both-settings on target/fast and $NIKAIA_OLD; failed on target/bins/94719a296862 (pre-fix, no error); pre-push green but adr-refs, red on ADR-views-v4 D37 in view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika (not mine)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --bless` writes no .stderr for a refusal test; `--bless-stderr` is needed, one wasted call
Disk freed: none (test cache 2.7G, 6.9G free on /, no new entry over 100 MB)
Reviewed: 0fa9330e6a40b5b5b58c7c90f2c863e40195b09ccac4fd3ce856ac6ce24955af
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
