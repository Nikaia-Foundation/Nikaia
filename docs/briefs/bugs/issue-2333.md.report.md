Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/an_annotated_local_keeps_the_stamp_of_a_lock_read.nika tests/compiler/tests/an_annotated_local_keeps_the_stamp_of_a_lock_read.stderr
Commit: An annotated local keeps the stamp of a value read from a lock, so its `set` is NK2205 (ADR-281 D23-D25)
Body: Traced: check_core_stmt.nika's typed `let` set `bound = want`, dropping the `Seen[T]` of the value; now a stamped value bound under an unstamped annotation is bound `stamped_type(want)` (check_places.nika). Probe `fn main() throws {\n let n: SharedMut[i64] = SharedMut(0)\n let k: i64 = n.get()\n n.set(k + 1)\n}` gave exit 0 on HEAD 588ece579, now NK2205 as `let k = n.get()` does; `let seen: Vec[i64] = order.get()` then `n.set(seen[0])` too.
Fixes: #2333
Tests: new an_annotated_local_keeps_the_stamp_of_a_lock_read (accepted, exit 0, on the unfixed binary; green --both-settings after); --filter seen/stamp/lock/door/shared_mut 105 passed; lower-std fixpoint stable; nikaia fmt unchanged; pre-push expectations 819/820, the one red process_inherit (stdout/stderr interleaved "888 stderr=err") passes twice alone on the new binary, flaky and not touched by this change
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An annotated local keeps a lock's stamp: `let k: i64 = n.get()` then `n.set(k + 1)` is now NK2205, as without the annotation (ADR-281 D25)
Issue: complete
Friction: pre-push's expectations step went red on process_inherit, whose child stdout and stderr interleave ("stdout=out\n888 stderr=err"), unrelated to the staged change
Disk freed: none (cache 1.9G, disk 8.9G free, no new entry over 100 MB)
Reviewed: 0d8163a2b8ee9541439a3dbab48fe9a69e181ba5f255d229c38c12a40443506e
Pushed: local c7ae9257baca795bc8cdb61ccf308472979393b4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
