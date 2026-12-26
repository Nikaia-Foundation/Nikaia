Result: done
Files: crates/nikaia-std/src/compiler/check_crossings.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_crossings.rs tests/compiler/tests/settle_under_a_catch.nika tests/compiler/tests/settle_under_a_catch.stdout
Commit: A cleanup's settle under a catch counts for the function's error type
Body: Traced: check_crossings_settle (check_crossings.nika) filed the function's settle call (cleanup::settle_failing) through check_core_call_on_reached while state.flow.swallowed held the enclosing catch, so the settle's Failure was filed as swallowed and main's error type stayed Thrown<IoError>; the emitter still wraps the body in settle_after, which needs E: From<Thrown<Failure>> (NK1343). The task is not the cause: a plain `let x = { let mut f = fs::open(...); 1 } catch { -1 }` in a throws main failed the same way. The settle is made at the function's end (ADR-297 D2), outside every catch, so it is now filed with swallowed cleared. Probe of the issue now prints `the task runs` / `2`; plain fs::open in main already lowered to Box<dyn Error>, the same widening.
Fixes: #3382
Tests: settle_under_a_catch (new; failed on $NIKAIA_OLD with NK1343 `Thrown<IoError>: From<Thrown<Failure>>`, passes now, --both-settings); --filter settle 4/4, --filter cleanup 20/20, --filter catch 56/56; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a value with a cleanup made under a `catch` (a caught block or value task) in a `throws` function no longer stops the build with NK1343; the function's error type takes in the settle point's failure.
Issue: wrong I7: the suspected cause (the emitter's error type for a task closure) was the checker filing the function's settle call as swallowed by the catch around where the value is made, task or not
Friction: none
Disk freed: none (target/nikaia-project-tests 1.9G, disk 8.9G free, no new entry over 100 MB)
Reviewed: becd6c5061a352d0dfbbb4eb12cf2a401602c45cc8a049ebf7babace3eb6a6a6
Pushed: local 8e71b1a480ba8801a8f5e9fd2b88af3dcf5c2cf1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
