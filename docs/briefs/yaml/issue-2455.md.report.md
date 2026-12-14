Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/an_outer_counter_set_from_an_inner_scan_keeps_its_index_proved.nika tests/compiler/tests/an_outer_counter_set_from_an_inner_scan_keeps_its_index_proved.stdout tests/compiler/tests/an_outer_counter_set_from_an_inner_scan_keeps_its_index_proved.bounds
Commit: bounds: a goal left open asks the loop whose counter a snapshot ties it to (#2455)
Body: Cause traced (bounds_walk.nika bounding_missed): the inner `bs[j]` goal read only j and bs.len(); the facts tying it on were two hops (`j >= j#4`, `j#4 == i`), and `tied` followed one, so the outer loop's `wanted` lacked `i` and bounding_loop_invariant dropped its candidate `i >= 0` as not useful (trace: `loop: offered c <= 0, c >= 0, i <= 0, i >= 0 / held where reached: c@108 == 0, i@108 == 0`). Fix: `tied` follows on through snapshot names (containing `#` or `@`) until none is new; the first hop is as before. Probe from the issue now prints `1 indexes, 1 proved` (was `0 proved`, `bs[j] checked ... ADR-361 D13, #1634`).
Fixes: #2455
Pushed: local 0d22d9c059873b2831387367bbfe35eeb94405ee
Tests: new an_outer_counter_set_from_an_inner_scan_keeps_its_index_proved (.bounds failed on the before binary: `bs[j] checked`, passes now, --both-settings green); all 162 tests/compiler/tests/*.bounds compared with check --bounds before/after: only the new test differs; packages/yaml check --bounds src/main.nika unchanged (66/66, 80/106); lower-std fixpoint holds (rebuild compiled nothing); clippy --all-targets -D warnings clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds: an index of an inner scan whose counter starts at the outer `while` counter (`let mut j = i ... i = j + 1`) is proved; a goal left open asks each loop a chain of snapshot facts ties it to (ADR-361 D2, #2455)
Issue: complete
Owner: none
Comment: #2453 the prover fix of #2455 landed: an outer `while` counter set from an inner scan's counter is proved; packages/yaml `fold` can move to push_between (its check --bounds report is unchanged by the fix itself)
Friction: none
Disk freed: none (target/nikaia-project-tests 2.5G, / 13G free, no new entry over 100 MB)
Reviewed: 38040cf722e1e46608503d9145b10e0d28eba4059a101fde1f3da81f8f5c53f2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
