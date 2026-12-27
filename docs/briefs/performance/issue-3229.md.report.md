Result: done
Files: none
Commit: none
Body: Nothing committed. The fix was already on develop: 44c1df413 "ADR-370 D2: a loop callee whose loop holds another loop is left to rustc" (Part of #3208) writes the loop-callee `#[inline(always)]` only on a body whose loops are not nested, takes n-body's `@inline(never)` out again and adds tests/compiler/tests/a_body_with_nested_loops_called_in_a_loop_is_left_to_rustc. At HEAD 5dbc5405e, n-body's emitted Rust has no inline attribute on `advance`, the same as before 0bc1be508, when rustc inlined it on its own and arm64 counted 65.09 M. fast.nika's and fast-unsafe.nika's `slot_of` (`slot_of__unchecked` in fast.nika) still get `#[inline(always)]`, so their 95.4 / 89.2 rows are not touched. The arm64 count still has to be read from the next develop run that holds 44c1df413 (supervisor, I9).
Fixes: none
Pushed: none
Tests: callgrind x86_64, n-body 200000 steps, built as perfgate builds it (opt-level 3, 1 codegen unit), target/fast/nikaia at 5dbc5405e, 2026-12-05: as written (no hint) 102,459,187; `@inline(always)` on advance 134,861,422 (the regression); `@inline(never)` 105,661,724 (3d672fca0's state); all three print the same output (md5 84e5ad26). nikaia test --filter: a_body_with_nested_loops_called_in_a_loop_is_left_to_rustc ok, a_call_in_a_loop_from_two_places_is_inlined ok.
Gate: green
Deviation: To-build items 1-3 were not built by this run: 44c1df413 (under #3208) had already found the cause, fixed it with nested-loop depth as the criterion, and added the test. This run checked that fix on x86_64; it did not count on aarch64 (no arm64 machine here).
Found: none
Needs: none
Changelog: none
Issue: broke I9: Done when needs a suite_arm64 / perf count, which only a CI run on GitHub gives, and no builder can run it; the issue's last comment waits for an owner criterion that 44c1df413 (Part of #3208) had already chosen (nested loops) without naming #3229
Owner: none
Comment: #3229 Already fixed on develop by 44c1df413 "ADR-370 D2: a loop callee whose loop holds another loop is left to rustc" (Part of #3208): a body with nested loops no longer gets the forced `#[inline(always)]`, and n-body's `@inline(never)` is removed again. At 5dbc5405e (x86_64 callgrind, 200000 steps), n-body's `advance` carries no hint and counts 102.46 M; forced `always` counts 134.86 M and `never` counts 105.66 M. fast.nika and fast-unsafe.nika keep `slot_of` `#[inline(always)]`. Close this once the next suite_arm64 / perf run that holds 44c1df413 counts n-body.nikaia within 1 % of 65.09 M.
Friction: none
Disk freed: scratch build dirs removed; target/nikaia-project-tests 1.8G, / 6.6G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7

Supervisor: accepted 2026-12-05; nothing to build, #3229 set blocked until the next arm64 perf count on develop holding 44c1df413.
