Result: done
Files: none
Commit: none
Body: `examples::no_example_is_neither_run_nor_declared` tripped on an untracked, ignored `examples/http/target/` (4.5 MB build cache) left in the lane's checkout after d44c055d51 moved the example to `packages/http`; no unpushed commit is at fault. Removed the directory; nothing to commit.
Fixes: none
Pushed: none
Tests: `examples::no_example_is_neither_run_nor_declared` ok after the removal (the suite log's other 2815 tests passed)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: a moved example folder stays behind in every checkout as its ignored `target/`, and `no_example_is_neither_run_nor_declared` then turns the short checks red (`examples/http/` after d44c055d51); other lanes' checkouts that built it before the move likely need `rm -rf examples/http`, or the test should pass over a directory holding only `target/`
Disk freed: 4.5 MB (examples/http)
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
