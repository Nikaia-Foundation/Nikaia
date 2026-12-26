Result: done
Files: none
Commit: none
Body: #3393 is a duplicate of #3396: the Found's probe (with `use std::time` added) prints `1` in 0.4 s on develop 8ec8482ee; fixed by "A task joining its own child under async(limit: n) gives its place back while it waits (ADR-async-v7 D38)" (Fixes #3396): the cause was the emitter lowering an explicit `x.join()` under a gate as `.on_line` (Waiting::pumping), not gate.rs give_back; tests/compiler/tests/async_limit_a_task_joining_its_own_child.nika already pins this exact probe, both shapes (inner group in the body and in a called function) at user-pool 1 and 2, so no new test or commit
Pushed: none
Tests: nikaia test --filter async_limit_a_task_joining_its_own_child ok; probe `target/fast/nikaia run p.nika` prints 1, exit 0
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected gate.rs Frame::give_back was not the cause; the fix for #3396 traced it to the emitter's `.on_line` lowering of `x.join()` (emit_core_args.nika); the probe lacked `use std::time` (NK1117)
Owner: none
Comment: #3393 Duplicate of #3396, fixed by "A task joining its own child under async(limit: n) gives its place back while it waits (ADR-async-v7 D38)"; pinned by tests/compiler/tests/async_limit_a_task_joining_its_own_child.nika (this probe, both shapes, user-pool 1 and 2). Can be closed.
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-12: accepted (duplicate of #3396, closed as duplicate; nothing to push)
