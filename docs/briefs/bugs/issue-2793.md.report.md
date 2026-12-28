Result: done
Files: none
Commit: none
Body: the Found's probe (`fn run() -> i64 { let h = async(handle) fn { fails(2) } catch { 0 }; let b = 1; return h.join() + b }`) passes on develop c5fa7a9f5 and prints `1`; it was fixed by "async: a handle carries its task's error set, checked and joined at its join (ADR-async-v6 D35, D40)" (8c6df5733, under #2799), which also added tests/compiler/tests/async_fail_handle_fallback_join_unwrapped.nika, the same program, so it is already pinned and no new test was added (ADR-async-v7 D35, D40: the fallback takes the whole set, the join throws nothing). task::Crashed is still added at a join when the task can panic (a receive, "A receive is a panic site...", ae50b2676), on purpose
Fixes: #2793
Pushed: none
Tests: target/fast/nikaia test --both-settings --project tests/compiler --filter async_fail_handle_fallback_join_unwrapped: 1 passed (binary built at HEAD c5fa7a9f5)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I13: filed from a Found the fix under #2799 (8c6df5733) had already made pass, with the test pinning it already in the tree
Comment: #2793 Already fixed by "async: a handle carries its task's error set, checked and joined at its join (ADR-async-v6 D35, D40)" (8c6df5733, #2799). tests/compiler/tests/async_fail_handle_fallback_join_unwrapped.nika is the same program as this issue's probe and passes on develop c5fa7a9f5. Close as already fixed.
Friction: the issue's one-line probe does not parse as a probe.nika snippet (it needs newlines in `if` blocks, and `Error("x")` is no function); `probe.nika --file` refuses a path outside the checkout
Disk freed: none; target/nikaia-project-tests absent, / 13G free of 252G, no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-01: accepted, already fixed by the fix for #2799 (8c6df5733), pinned by async_fail_handle_fallback_join_unwrapped
