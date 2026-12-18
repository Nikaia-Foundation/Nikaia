Result: done
Files: crates/nikaia-std/src/compiler/check_core_call.nika crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_places.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_places.rs tests/compiler/tests/a_method_of_a_seen_value_given_to_set_is_refused.nika tests/compiler/tests/a_method_of_a_seen_value_given_to_set_is_refused.stderr tests/compiler/tests/a_seen_option_can_be_null.nika tests/compiler/tests/a_seen_option_can_be_null.stdout
Commit: a method called on a seen value hands back a seen value (ADR-281 D23)
Body: Probe `fn main() throws {\n let n: SharedMut[i64] = SharedMut(0)\n let k = n.get()\n n.set(k.abs())\n}` was exit 0 on HEAD 0a4ad1bc9, and so was `n.set(seen.first() ?? 0)` with `seen = order.get()` from a `SharedMut[Vec[i64]]`; both now draw NK2205 as `n.set(k + 1)` does (ADR-281 D23 names `stand.abs()` as stamped, D25 first shape). Cause traced as the issue said: check_core_call_on_undescribed (check_core_call_on.nika) unwraps `Seen` and recurses on the held type, and stamped_through (check_places.nika) looked only at the arguments. Fix: the `Seen` branch records the receiver in `flow.stamped_receivers`, check_core_call_on_described passes `receiver_seen` to stamped_through, and check_core_method_called reads the shapes after the call (sum's type, collect, filter patterns, copied walks) on the unstamped receiver and result and stamps the result again at the end (check_core_method_restamped). Without that, `seen.iter().sum()` became NK1343 (Sum<&i64>, a lost `summed` fact). Same run, same function: stamped_through stamped an option outside, `Seen[i64?]`, so `match half(k) { null => ... }` with a seen `k` was NK1256 "never null" on HEAD; it now stamps inside (`stamped_type`, `Seen[i64]?`). Pinned by a_seen_option_can_be_null. That is one commit, not two, because both fixes live in stamped_through and its lowered file.
Fixes: #2334
Pushed: local 23fb798193db99efaf77a5e1310ba60fb1b1e3ed
Tests: new a_method_of_a_seen_value_given_to_set_is_refused (.stderr, 2x NK2205) and a_seen_option_can_be_null (.stdout) pass --both-settings and both FAILED on $NIKAIA_OLD (0a4ad1bc94a6); nikaia test --filter seen/lock/stamp/update/poison/immutable_/shared_mut/async_two/async_updates in tests/compiler: 93 passed, 0 failed; probe matrix of 14 method shapes on seen values (abs, typed let, arithmetic, map/collect declared and open, cloned, filter, retain, for over iter, contains, len as f64, match on first, max, f64 sum, update) all run with the old binary's output; lower-std fixpoint (lowered.rs digest unchanged on a second build); cargo fmt, clippy -D warnings, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method called on a value read from a lock keeps its stamp: `lock.set(k.abs())` and `lock.set(seen.first() ?? 0)` are refused with NK2205 (ADR-281 D23), and an option handed back for a seen value can be `null` again.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.5G, / 8.1G free, no new entry over 100 MB)
Reviewed: 5bf1dd71974a869bfe158fd2b1a53bc4ace530f68860c4416acf19d0a71180c1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
