1. **Most cost:** very little. It took one wasted turn because `scripts/probe.nika --file` refuses a path in the scratchpad, and one more because the issue's probe stopped at NK1161 and NK1201 (no `impl Error for Bad`) before it ever reached the join.
2. **Looked up:** which commit fixed the bug and which tests pin it. `git log -400 | grep join|fallback` led to the fix for #2808, and grepping `join() catch` in `tests/compiler/tests` found the two tests. The brief could have said "#2808 landed after this Found was written".
3. **Checks:** the binary-vs-HEAD check, the probe in both forms (handle and detached), and `nikaia test --both-settings --filter async_fail_` (25 passed). The test run was mostly redundant, since the driver runs those tests anyway, but it was cheap.
4. **One change:** before queueing an issue a Found filed, the driver could run the Found's probe on the tip and grep `tests/compiler/tests` for its key line. If it passes and a test pins it, the driver closes the issue with no builder run.
5. **What the issue lacked:**
   - `broke I5`: the probe doesn't compile as filed, because it lacks `impl Error for Bad`.
   - `broke I13`: the issue was filed after the fix for #2808 had landed with tests that pin the same probe.
   - `wrong I7`: the traced cause (the fallback compiled inside the task) no longer holds. `task::Hold` now gives the failure to a join under `catch`.
6. Fact: Core | `scripts/probe.nika --file F` takes only a path below the working directory, so a scratchpad probe runs as `cd $S && /home/user/Nikaia/target/fast/nikaia run F.nika`.
   Fact: Probes | A probe that throws a struct needs `impl Error for X { fn message(ref self) -> String { … } }` beside it, or NK1161 and NK1201 stop it before the code under test.
7. Fact: Lowering and lower-std | A handle's failure is held in `task::Hold` (`task.rs`, `task/group.rs`) until the join; a join under `catch` takes it via `handing().join` (checker fact `handed_joins`), else the fallback runs. Pinned by `async_fail_{handle,detached}_failure_caught_at_join` (fix for #2808, 2026-11-29, 27aa57817).
