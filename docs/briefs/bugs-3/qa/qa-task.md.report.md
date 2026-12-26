Result: done
Files: none
Commit: none
Body: The one red test (examples::no_example_is_neither_run_nor_declared) was caused by no unpushed commit: this checkout held a leftover examples/http/ with only ignored build output (target/, 0 tracked files), left after d44c055d51 moved the example to packages/http. Deleted; no source changed.
Fixes: none
Pushed: none
Tests: cargo test --profile fast -p nikaia --test it -- examples::no_example_is_neither_run_nor_declared: 1 passed. The other 2815 tests of that run had passed in the driver's log.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: A directory removed or moved on develop stays on disk in every checkout that built it (ignored target/), and no_example_is_neither_run_nor_declared then turns that lane red; other lane checkouts with examples/http/target will hit the same until it is deleted (or the test skips a directory holding only target/).
Disk freed: 9.1M (examples/http/target); test cache 3.5G, 15G free
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
