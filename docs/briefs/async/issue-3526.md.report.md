Result: done
Body: nothing left to build: a8866cc9c built the std half, and the #3534 commits ("Start tasks on a stepper with async(on: s), and drain them at group end (ADR-steps-v1)", "std.contracts: ledger entry for task::Steps::to_next_sleeper") built on:, the D8 drain, the Part II text, the tests and the README row; this run checked Done when at cbb143ded and committed nothing
Pushed: none
Tests: nikaia test --project tests/compiler, 7 filters (a_task_on_a_stepper_runs_across_two_ticks, a_yield_in_a_stepper_task_waits_for_the_next_tick, an_advance_wakes_a_stepper_sleeper_at_its_time, a_stepper_task_failure_reaches_the_report_and_the_group, a_group_end_drains_its_sleeping_stepper_task, a_function_over_a_clock_takes_the_real_clock_and_a_steppers, stepper_tasks_run_in_the_order_they_became_ready): 7 passed; the issue's probe in Part II's spelling (`task::Steps()`, `10.millis()`) prints a then b across two ticks
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I5: the probe is written in ADR-steps-v1's sketch spelling, `task::Steps.new()` and `time::Duration.from_millis(10)`, and as written it draws NK1171 (`fn() -> task::Steps` has no method `new`; `fn(secs: u64, nanos: u32) -> time::Duration` has no method `from_millis`); Part II (20-nikaia-advance.md, the async(on: s) paragraph) spells it `task::Steps()` and `10.millis()`, and in that spelling it passes
Comment: #3526 Every To build item is on develop (a8866cc9c and the #3534 commits), and the seven tests pass at cbb143ded. The probe works in Part II's spelling, `task::Steps()` and `10.millis()`, so this issue can be closed. ADR-steps-v1 lines 42 and 76 still use the sketch spelling `task::Steps.new()` and `time::Duration.from_millis`.
Friction: none
Disk freed: none; target/nikaia-project-tests not present, / 56G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
Supervisor: 2026-12-13: accepted (nothing left to build; every To build item is on develop by a8866cc9c and the #3534 commits)
