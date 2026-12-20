Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs tests/compiler/tests/a_detached_handle_pushed_into_a_written_list_of_handles_fits.nika tests/compiler/tests/a_detached_handle_pushed_into_a_written_list_of_handles_fits.stdout tests/compiler/tests/a_handle_a_for_over_a_list_lends_is_not_joined.nika tests/compiler/tests/a_handle_a_for_over_a_list_lends_is_not_joined.stderr
Commit: A task handle that a for or a let over a place lends is NK2106 at its join, and a made handle fits a written list of handles (ADR-async-v7 D40)
Body: check_core_method_a_handle_taken refuses join/cancel/detach on a lent handle as NK2106 (it was rustc NK1343, a move out of a borrow, ADR-094 D4); check_core_call_on_names_fit lets a checker-made TaskHandle (3 args, D40) fit a written TaskHandle[T] by Ty::fits, so `handles.push(async(detached) fn { 10 })` into Vec[TaskHandle[i64]] is no longer NK1102; a throwing task is still refused.
Fixes: #2913
Tests: both new tests pass --both-settings on HEAD's build; unfixed ($NIKAIA_OLD 87fdcb27f600) the fits test failed with NK1102 `expects TaskHandle[i64] ... passing TaskHandle[i64]` and the lent test with rustc NK1343; filters handle 48, join 46, detach 19, task 104, async 185 all ok; clippy, fmt, pre-push green; lower-std fixpoint stable
Gate: green
Deviation: the issue's `for h in handles { h.join() }` cannot print 10: a for lends its elements (ADR-094 D4) and join takes the handle (ADR-async-v7 D12), so it is now NK2106 and the test's pop form prints the value
Found: `struct Bad { why: String }` `impl Error for Bad { fn message(ref self) -> String { return self.why.clone() } }` `fn risky(n: i64) throws -> i64 { return n }` `fn main() throws { let h: TaskHandle[i64] = async(detached) fn { risky(10) } }` gives today on HEAD's build "error[NK1103]: This value is `TaskHandle[i64]`, but the `let` declares `TaskHandle[i64]`." and should name the error set the task throws (ADR-async-v7 D40 handle carries it); suspected `shown_named` in ty.nika hides the D40 args, check: print the Ty in the message
Needs: none
Changelog: Task handles: a `join()`, `cancel()` or `detach()` on a handle only lent (a `for` over a list) is refused as NK2106 instead of a rustc error, and a handle `async(detached)` makes can be pushed into a `Vec[TaskHandle[T]]`.
Issue: wrong I7: the bare name "TaskHandle" match is not the cause; `task::TaskHandle` is NK1135 today (TaskHandle is a prelude built-in), the NK1245 shape does not reproduce; the live defects were the arity mismatch of D40 in names_fit and the unrefused join on a lent handle
Comment: #2913 `task::TaskHandle` is NK1135 though Part III B.2 lists TaskHandle under `// std::task`; no decision yet whether the path form should name it
Friction: `nikaia test --bless` does not create a missing .stderr, written by hand; NK2106 .stderr ends with a blank line, not "1 type error", cost a test round
Disk freed: none, cache 2.7G kept, disk 6.4G free of 252G, no new cache entry over 100 MB
Reviewed: 7e4b4563e3af1e44f5a4780f34f38e5d05b81adf8d55fb62dd2b149b27f045d8
Pushed: local a091205873d29507926dfa656b3085f39dfad106
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-02: auto-accepted (Result/Deviation as written)
