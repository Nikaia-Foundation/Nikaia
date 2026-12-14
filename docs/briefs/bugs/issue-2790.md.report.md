Result: done
Body: the Found's probe (both `async(handle)` and `async(detached)`, with `impl Error for Bad` added, which the Found's snippet lacked and which NK1161 asks for) prints `join caught bad` then `9` on develop 2783ab04e; fixed by "async: hold a handle's failure until its join; the fallback runs there or on detach/drop (ADR-async-v6 D22, D40)" (Fixes #2808), which already pins both shapes as tests/compiler/tests/async_fail_handle_failure_caught_at_join.nika and async_fail_detached_failure_caught_at_join.nika (the Found's exact probe plus a plain join); no new test, nothing committed
Pushed: none
Tests: nikaia test --both-settings --project tests/compiler --filter async_fail_ 25 passed, the two pinning tests ok; probe run on target/fast/nikaia built at HEAD 2783ab04e
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: the Found's probe lacks `impl Error for Bad`, so copied as written it stops at NK1161 and NK1201 before reaching the join; broke I13: the issue was filed after its fix under #2808 had landed with tests that pin the same probe
Comment: #2790 Already fixed by the fix for #2808 (commit "async: hold a handle's failure until its join; the fallback runs there or on detach/drop (ADR-async-v6 D22, D40)"), pinned by tests/compiler/tests/async_fail_handle_failure_caught_at_join and async_fail_detached_failure_caught_at_join; the probe prints `join caught bad`, `9` on develop 2783ab04e. Can be closed.
Friction: scripts/probe.nika --file refuses a scratchpad path (needs a path below the working directory); ran `nikaia run` from the scratchpad instead
Disk freed: none (project-tests cache absent; / 13G free of 252G)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-01: accepted, already fixed by the fix for #2808 (pinned by async_fail_handle_failure_caught_at_join / async_fail_detached_failure_caught_at_join), nothing to commit
