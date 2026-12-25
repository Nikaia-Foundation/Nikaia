Result: done
Files: crates/nikaia-std/src/compiler/check_core_call.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs tests/compiler/tests/a_code_parameter_that_may_pause_in_a_door_is_nk2202.nika tests/compiler/tests/a_code_parameter_that_may_pause_in_a_door_is_nk2202.stderr
Commit: A code parameter that may pause, run inside a lock, is NK2202
Body: Reproduced on develop c87b462c7: the probe drew NK1343 (rustc: cannot add AsyncFnMut CallRefFuture to i64). Cause traced: check_core_call.nika, the run_code branch of the named-call path (a code parameter run in place) never called a_call_that_may_pause, unlike check_core_call_kept (#831), so NK2202 (a door block is sync, ADR-281 D14) and NK2209 never fired. The branch now asks it with the fn type's is_sync. Probe now: `error[NK2202]: `f` can pause, but you're holding a lock here.`, same wording and span as a named pausing call; `f: fn() -> i64 sync` still prints 3.
Fixes: #2200
Tests: new a_code_parameter_that_may_pause_in_a_door_is_nk2202 green --both-settings, failed on $NIKAIA_OLD (NK1343); tests/compiler filters door, pause, lock, par_, code, sync, nk2202, access green; lower-std twice (old then new binary) no refusal, fixpoint build unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A parameter of code without `sync` called inside a door block is refused with NK2202 instead of an internal compiler error.
Issue: complete
Friction: none
Disk freed: none (cache 560M, 8.6G free, no new entry over 100 MB)
Reviewed: 700aa2ab1fd8cb321c8058aaf007f715243666341ed3992dac39a41d46635bea
Pushed: local 44ef610d1f04a354b39a2f447f49c3c9d0effc58
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
