Result: done
Files: crates/nikaia/tests/it/examples.rs
Commit: tests: a directory under examples/ that holds only build output is no example
Body: `examples/http` moved to `packages/http` (d44c055d51, #4656); a checkout that had built it keeps `examples/http/target/`, which `no_example_is_neither_run_nor_declared` read as an unchecked example. The test skips a directory holding nothing but `target/`; this checkout's leftover was also deleted.
Pushed: local 570f87f267b8bdbade57a5b712bc489a810855c7
Tests: examples::no_example_is_neither_run_nor_declared failed in suite.log, passes with the leftover present; cargo fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: 15M (examples/http/target)
Reviewed: 8943651c103c2b7158a5a6e35e6f4de8a0b85ce8d2bc8a9f32e91afb47b54838
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
