1. **Most cost:** very little. The run took six tool calls. The only real expense was running the seven stepper tests, which took a few minutes, and running the issue's probe twice because of its spelling.
2. **Looked up:** whether #3534 had really built the rest (git log), and the spelling Part II gives `task::Steps` (`20-nikaia-advance.md`, the `async(on: s)` paragraph). The brief could have said that every *To build* item was already on `develop` under #3534 and that only a check of *Done when* was left.
3. **Checks run:** the git log for #3534 and #3526, the stale-binary check, seven `nikaia test` filters, two probes and the disk check. None was wasted. The first probe was needed to show that the issue's own spelling fails.
4. **One change:** when every issue a comment says the rest was "filed" under is closed, the driver should not start a builder. Or it should hand over a verify-only brief that names the tests to run and says to close the issue.
5. **Issue:**
   - `wrong I5`: the probe uses ADR-steps-v1's draft spelling, `task::Steps.new()` and `time::Duration.from_millis(10)`, and both draw NK1171. The spelling that compiles is Part II's: `task::Steps()` and `10.millis()`.
   - `rules-gap`: an issue whose rest was moved to another issue (#3534) that is now closed is not marked to be closed or re-checked, so it reaches a builder anyway.
6. Facts:
   - `Fact: Core | An issue whose comment says the rest was filed as #N, with #N closed, is checked against its Done when (tests and probe) and reported done with nothing committed; nothing is rebuilt.`
   - `Fact: Core | A probe copied from an ADR sketch may use spellings Part II later settled otherwise (task::Steps.new() is task::Steps(); time::Duration.from_millis(10) is 10.millis()), so check the Part II paragraph before reading NK1171 as a defect.`
7. Facts for this area:
   - `Fact: Async and tasks | The steps-v1 tests are tests/compiler/tests/{a_task_on_a_stepper_runs_across_two_ticks, a_yield_in_a_stepper_task_waits_for_the_next_tick, an_advance_wakes_a_stepper_sleeper_at_its_time, a_stepper_task_failure_reaches_the_report_and_the_group, a_group_end_drains_its_sleeping_stepper_task, a_function_over_a_clock_takes_the_real_clock_and_a_steppers, stepper_tasks_run_in_the_order_they_became_ready}.nika, and all 7 passed at cbb143ded (2026-12-13).`
   - `Fact: Async and tasks | async(on: s) works only as a statement in a function that may pause (ADR README row of steps-v1, #3534), and its value form and async(deferred) refuse it for now.`
