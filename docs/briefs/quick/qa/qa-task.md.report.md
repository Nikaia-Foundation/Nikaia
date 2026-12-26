Result: done
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: examples::no_example_is_neither_run_nor_declared passes after removing the leftover (red in suite.log before: 2815 passed, 1 failed); no tracked file changed
Gate: green
Deviation: deleted the git-ignored, untracked examples/http/target (12M, dated Dec 21) from the lane's checkout; nothing committed
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: the short checks went red on no commit: examples/http moved to packages/http (d44c055d51, #4656) and its ignored target/ stayed behind, which no_example_is_neither_run_nor_declared counts as an example that checks nothing; another checkout with the same leftover goes red the same way
Disk freed: 12M (examples/http)
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
