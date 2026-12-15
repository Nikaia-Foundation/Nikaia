Result: done
Files: crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/async_fail_handle_fallback_caught_at_join_in_main.nika tests/compiler/tests/async_fail_handle_fallback_caught_at_join_in_main.stdout
Commit: emit: a join under catch in a Thrown channel without a crash opens the handle's OrCrash as the box (ADR-async-v7 D22, D35)
Body: Probe `use std::time` + `fn slow() -> i64 throws { time::sleep(5.millis()); return 1 }  fn main() throws { let h = async(handle) fn { slow() } catch { println("fallback"); 7 }; let n = h.join() catch { println(f"join caught {error}"); 9 }; println(f"{n}") }` gave NK1343 "no method named `split` found for enum `OrCrash<E>`" on develop aaa99723c, now prints 1 (ADR-async-v7 D22: the join's catch takes the held failure; the task succeeded). Cause traced: emit_core_flow.nika emit_core_try_catch, the join branch set named=true for any `Thrown<` scope channel, but the handle's group channel is `task::OrCrash<Thrown<E>>` (emit_async_tasks_channel, D35) whenever the envelope holds no crash, so `error.split()` met OrCrash. Now named only when the envelope holds a crash (emit_channel_holds_a_crash), else the handler opens the box (`error.into()`, OrCrash has From into the box), as a Box-channel main already did.
Fixes: #2945
Tests: new async_fail_handle_fallback_caught_at_join_in_main fails on $NIKAIA_OLD (NK1343) and passes on the new binary, both settings; --filter join 49 ok, async_fail 27 and catch 42 ok after re-running alone 4 programs that reported "settings disagree" in the batched run (each ok alone on the new binary and on $NIKAIA_OLD); lower-std fixpoint (second build leaves lowered unchanged); clippy, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fix: a handle task with a fallback, joined under `catch` in a function whose error set is a single type, compiles (the handler gets the failure or crash in the box) (#2945)
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 6.8G free)
Reviewed: 9ae45f11061717e2a31f9646ca153d383b4338a3a78d666b13361d13df461204
Pushed: local b16577330b44a7f3024417019ed4c6faaa528a97
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
