Result: done
Files: crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_return_in_a_detached_task_draws_no_warning.nika tests/compiler/tests/a_return_in_a_detached_task_draws_no_warning.stdout tests/compiler/tests/a_return_in_a_detached_task_draws_no_warning.stderr tests/compiler/tests/known/a_return_in_a_detached_task_draws_no_warning.nika tests/compiler/tests/known/a_return_in_a_detached_task_draws_no_warning.stdout tests/compiler/tests/known/a_return_in_a_detached_task_draws_no_warning.stderr
Commit: A `return` in a detached task's body draws no unreachable warning
Body: Traced: `emit_core_flow.nika` wraps a failing task body as `{ let __nikaia_task = BODY; Ok::<_, C>(__nikaia_task) }`; a body that leaves only by `return` (`{ return Ok(5); }`) makes the wrap unreachable, and rustc's `unreachable_code` came back as "warning: Unreachable expression." at the `let w` line. Probe `fn main() throws { let w = async(detached) fn { return 5 }; println(f"{w.join()}") }` printed that warning and 5 on develop (15fd7b453), prints 5 alone now. Fix: `#[allow(unreachable_code)]` on the wrap's `Ok(..)`, also on the deadline-bound twin `Ok(__nikaia_value)`. The known test moves from tests/known/ into tests/.
Fixes: #3540
Pushed: local 755456b9f1bfe6cafddcf638eed92c106c9d4322
Tests: a_return_in_a_detached_task_draws_no_warning --both-settings ok on the new binary, FAILED on $NIKAIA_OLD (the warning); lower-std fixpoint clean (second lower-std changed nothing); pre-push green incl. expectations (931 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `return` in an `async(detached) fn` body no longer draws a false "Unreachable expression" warning.
Issue: complete
Friction: none
Disk freed: none (cache 447M, disk 48G free)
Reviewed: dd23df6296e21d2d42becd326f854bdbdc4dd5f0680033d2e0429c72d90fef59
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
