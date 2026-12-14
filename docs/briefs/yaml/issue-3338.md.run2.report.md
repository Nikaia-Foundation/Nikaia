Result: blocked
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: probe only, target/fast/nikaia at HEAD 6c18b9736 (no compiler commit newer than the binary)
Gate: green
Deviation: none
Found: the probe's `ref` form still reaches rustc at 6c18b9736: `fn core_suffix(s: ref String, p: String) -> String? sync { let mut full = s; if p.len() > 0 { full = f"{p}{full}" }; return full.strip_prefix("!!") }` called from `fn named_kind(s: ref String) -> i64 sync` on a match binding `s => named_kind(s)` of a `String?` gives NK1261 "redundant" on both params, then NK1343 "Rustc output: cannot return value referencing local variable `full`" at `return full.strip_prefix("!!")`; it should build (the checker accepted it); the test that pins this issue's probe cannot pass until it does, the supervisor's 2026-12-12 comment queues #3632 and #3633 before this rerun
Needs: #3632, #3633
Changelog: none
Issue: broke I8: the dependency on #3632 and #3633 is only in a supervisor comment ("queued before the rerun"), not a `Needs #N` line, so the driver queued the issue while both are open
Owner: none
Comment: #3338 Rerun 2026-12-12 at 6c18b9736 stopped at once: #3632 and #3633 are still open, and the `ref` form of the probe still ends in NK1343 (`cannot return value referencing local variable full`), so no test can pin it yet. Add `Needs #3632, #3633` to the body.
Friction: none
Disk freed: none; target/nikaia-project-tests 4.8G, / 8.7G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Needs: #3632, #3633, #3641
