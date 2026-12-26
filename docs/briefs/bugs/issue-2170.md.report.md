Result: done
Files: crates/nikaia-std/src/compiler/check_arms.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arms.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/a_map_read_beside_an_owned_arm_is_copied_out.nika tests/compiler/tests/a_map_read_beside_an_owned_arm_is_copied_out.stdout tests/compiler/tests/map_reads_in_every_arm_stay_a_view.nika tests/compiler/tests/map_reads_in_every_arm_stay_a_view.stderr
Commit: A map's read beside an owned arm is copied out; arms that are all reads stay a view
Body: Reproduced on HEAD 7f34ccfbe: `let n = match lit { true => 3, else => m.get(k) }; return n` (and `m[k]` in either arm, `if lit { m[k] } else { 3 }`, `[m[k], 3, null]`) passed the checker and rustc refused them with NK1343 (Option<{integer}> vs Option<&i64>); `match lit { true => m[k], else => m[k] }` and `{ true => m[k], else => null }` with `return n` failed alike. Cause traced: `arms_meet_at_null` (check_arms.nika) met the arms into an owned `i64?` without marking the read arm in `copied_reads`, and the `let` (check_core_stmt.nika) did not see a choice of reads as a map read. Fix per the supervisor's decision (ADR-293 D15 / ADR-387 D1): new `reads_beside_an_owned_arm` marks each map-read arm whose value copies in `copied_reads` when one arm is owned (a number or a known non-view value), so the emitter writes `.copied()`; new `check_core_stmt_arms_all_reads` makes a `let` of a `match`/`if` whose arms are all reads (or `null`) a map view, so `return n` is NK1104 as `let n = m[k]; return n` is. Now: the owned-arm shapes print `3 5` / `5 3`, the all-reads shapes give NK1104, `let v: i64 = n ?? 0` over all reads still runs.
Fixes: #2170
Tests: new a_map_read_beside_an_owned_arm_is_copied_out and map_reads_in_every_arm_stay_a_view (both settings) green, both FAILED on $NIKAIA_OLD (rustc NK1343); `--filter map_read` 12 and `--filter arm` 65 green both settings; lower-std fixpoint (lowered md5 equal after a rebuild); clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `match`, an `if` or a list whose arms join a number with a map's read is an owned `T?` (the read is copied out); arms that are all reads stay a view and are refused with NK1104 where an owned `T?` is wanted, instead of a rustc error.
Issue: complete
Friction: `nikaia test --bless --filter NAME` wrote no `.stderr` for a new refusal test (it reported the test FAILED); the file was written from `nikaia check`.
Disk freed: none
Reviewed: 554d99652960edda8bb8c52624ba820665e2d00181367bf33233e636681f22df
Pushed: local 1b43b5542c9cb2497364af416cbc2692d9c4e569
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
