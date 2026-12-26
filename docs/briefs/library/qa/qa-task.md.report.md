Result: done
Files: none
Commit: none
Body: red `examples::no_example_is_neither_run_nor_declared` came from the checkout, not a commit: `examples/http/` held only the ignored `target/` left from before d44c055d51 (#4656) moved it to `packages/http`; removed it.
Fixes: none
Pushed: none
Tests: `cargo test --profile fast -p nikaia --test it -- examples::no_example` 1 passed; the short-checks run had 2815 passed, this one failed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: any checkout that built `examples/http` before #4656 keeps `examples/http/target/` and turns this test red until the directory is removed (`rm -rf examples/http`); the test skips a directory named `target`, not one holding only `target/`, and was left unchanged
Disk freed: 1.6M (examples/http); test cache 6.7G, 15G free
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
