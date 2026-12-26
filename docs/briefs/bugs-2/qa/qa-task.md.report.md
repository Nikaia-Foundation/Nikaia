Result: done
Files: crates/nikaia/tests/it/examples.rs
Commit: A directory holding only a leftover `target/` is not an example
Body: d44c055d51 moved examples/http to packages/http; a checkout that had built it keeps the ignored target/, and examples::no_example_is_neither_run_nor_declared read it as an unchecked example.
Pushed: local 006c2806e16755a76fd311f65be683ffca5206c3
Tests: examples::no_example_is_neither_run_nor_declared fails in the driver's log with the leftover present, passes with it after the change; cargo fmt, clippy, pre-push
Gate: green
Deviation: removed the ignored leftover examples/http/ from this checkout
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: crates/nikaia-compiler/src/emit_below.nika and emit_grammar.nika are modified and uncommitted in this checkout, not by QA; left untouched
Disk freed: 6.7M
Reviewed: c0c6505996869f3e564d1aad5b8083251cb8090bea2e28b5103e6ae7a64af912
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
