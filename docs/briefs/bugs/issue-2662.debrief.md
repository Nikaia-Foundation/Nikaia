1. **Most turns:** comparing the 98 tests that bind detached tasks, old binary against new, and then working out for each of the 6 refusals whether it was a real race or a child-task false refusal it inherited (the c1–c6 probes).
2. **Looked up:**
   - ADR-races-v1: whole `println` lines are order-free, `print` draws NK2104, commuting lock updates are allowed (D3).
   - ADR-281: `wait_until` D39, `set(after:)` D26, `update_all` D18.
   - That `facts.async_waits` is read by the emitter, so detached tasks needed a map of their own.
   - The path from `check_walks_tasks_in` to `tasks_meet_on_nothing`.
3. **Checks:**
   - Run: the issue probe on the old binary, one cycle (`lower-std`, build, `lower-std`), the 98-test comparison, the child-twin probes.
   - Wasted: the probe in its `println` form (order-free now, so it proves nothing), and the restore-and-rebuild at the end (2 min).
4. **One change:** a decision that widens a check should list the existing tests it newly refuses, measured before it is filed. The builder would then have known at once whether the run is a fix or a blocked one.
5. **What the issue lacked:**
   - `wrong I5`: the probe uses `println`, which is order-free now; it needs `print` to show the gap.
   - `wrong I5`: the test the issue names was already rewritten so its output no longer depends on scheduling.
   - `broke I10`: the D7 decision did not name the detached tests it would refuse, or the child-task false refusals behind them.
   - `knowledge: Core | facts.async_waits feeds the emitter (emit_core_args, emit_function), so a checker-only fact needs its own field in check_facts.nika.`
6. **Traps:**
   - `Fact: Core | A race probe written with whole println lines is order-free under ADR-races-v1 and checks clean; use print to draw NK2104.`
   - `Fact: Core | Restoring your own files after a reverted draft needs a rebuild of target/fast before the report, else the next builder's binary is not HEAD.`
7. **For the next builder here:**
   - `Fact: Async checker | Task windows: check_walks_tasks_in, check_walks_child_window and tasks_meet_on_nothing in crates/nikaia-std/src/compiler/check_walks.nika; groups are filled in check_async_block in check_core_stmt.nika.`
   - `Fact: Async checker | At dc0d523fb (2026-12-13), child tasks still draw a false NK2104 for a lock update through a callee, wait_until, set(after:) and update_all; the inline commuting update checks clean.`
   - `Fact: Async checker | At dc0d523fb (2026-12-13), the draft in scratchpad issue-2662/detached-d7.diff refuses 6 of the 98 tests that bind detached tasks and gives 7 more an NK2127 warning.`
