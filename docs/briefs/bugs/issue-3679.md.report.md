Result: done
Files: crates/nikaia-compiler/src/check_walks.nika crates/nikaia-compiler/src/touch.nika crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered/touch.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/races_update_all_names_its_locks.nika tests/compiler/tests/races_update_all_names_its_locks.stdout tests/compiler/tests/races_update_all_meets_a_door_on_its_lock.nika tests/compiler/tests/races_update_all_meets_a_door_on_its_lock.stderr
Commit: update_all and access_all name the locks they reach, in a task and through a callee (ADR-288 D23)
Body: Two defects behind #3679. (A) An inline `update_all(left, right)` / `access_all` in a task reached nothing (no std signature, ADR-281 D17, so NoTouches): beside `left.set(5)` it ran and printed 1006; check_walks_lock_door now makes each lock argument a door (write for update_all, read for access_all). (B) A callee's `update_all(a, b)` left an unnamed `lock write` in its ledger that met every other lock (`move(left, right)` beside `other.set(3)` drew NK2104); touch.nika door_at now records the parameter locks and methods_reach drops the unnamed lock touch absorbed from std's entry. The issue's two-task program now draws NK2104 "Both reach the lock `left`, and one writes it", by design under ADR-288 D23 (update_all writes each lock) and ADR-races-v1 D3 (only `update` with a commuting body meets nothing).
Fixes: #3679
Tests: races_update_all_names_its_locks and races_update_all_meets_a_door_on_its_lock pass --both-settings; both failed on the unfixed binary 71eb7d7cb (NK2104 on `other`; ran and printed 2 / 1007 instead of refusing); --filter races/lock/touch/shared pass; lower-std fixpoint clean
Gate: green
Deviation: the issue's program keeps NK2104 (by design: ADR-races-v1 D3 exempts only a commuting `update`, not `update_all`); the fix is the two defects in reaching update_all's locks
Found: ADR-races-v1 D3 lets only `update` with a commuting body meet nothing; `update_all` with commuting per-lock bodies is not covered, no decision yet: `fn move(a: SharedMut[i64], b: SharedMut[i64]) -> i64 { update_all(a, b) fn(mut from, mut to) { from -= 1; to += 1 }; return 1 }` with `let l = async(handle) fn { move(left, right) }; let r = async(handle) fn { move(right, left) }` gives `error[NK2104] ... Both reach the lock \`left\`, and one writes it.` today (nikaia check, HEAD + this fix); it would check clean if D3's commuting rule extended to update_all per lock (suspected place: touch.nika door_at, the `lock(n) add` how of #3676)
Needs: none
Changelog: update_all and access_all name their locks: in a task they now meet a write to the same lock, and through a callee no longer meet an unrelated lock
Issue: wrong I7: the cause was not check_walks_lock_door reaching a generic `lock`, but no door for a call (task walk) and an unnamed std `lock write` absorbed into the callee ledger (touch.nika methods_reach); "should check clean by D18" is not backed, D3 covers `update` only
Friction: --bless did not write the .stderr of a new refusal test; written by hand from nikaia check
Disk freed: none; cache 764M, disk 43G free of 252G (39% used), no new cache entry over 100 MB
Reviewed: b13583290dc04f3d175f43609d5651d81d3d1a5282a7b491a470b98fe0477ad9
Pushed: local e65e8f31e8e0f6e665f4482a68f29ba62910d448
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
