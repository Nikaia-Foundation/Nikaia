Result: done
Files: crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_crossing_shared_value_is_verified_by_kani.nika tests/compiler/tests/a_crossing_shared_value_is_verified_by_kani.stdout
Commit: Kani run tracks heap objects up to 1024 elements: a crossing lock's harness finishes (ADR-proof-kani-v1 D4 amendment 4)
Body: Cause (--verbose): Kani makes each allocation one byte object, and CBMC tracks the fields of an object only up to --max-field-sensitivity-array-size (default 64). A lock::Crossing<(i64,i64)> is 512 bytes (its Block 376), so its fields read as anything, and task-block's hand_back find (lib.rs:332) and Block::drop's chunks.drain loop (lib.rs:1466) never closed. project_drive_cargo_kani now passes -Z unstable-options --cbmc-args --max-field-sensitivity-array-size 1024 (project_drive_kani_field_limit), which builds D4 amendment 4 in code. New test: a pub fn returning SharedMut (an Arc<Crossing>) that stores through set.
Fixes: #4284
Tests: probes with the flag at 1024, Kani 0.68.0, 2026-12-20: Box+drop 5 s, Box+access+forget 6 s, Arc+access 10 s, Arc<Crossing<String>> 9 s (0 failed each); same three without it: >200 s; map probe 128->27 s, 1024->35 s (0/7301 failed); tools/kani.nika on the new test proved 1 harness (old binary: killed at 420 s, so the test fails before the fix), with a_dropped_block_vec and a_contract_harness also proved, 53 s in total; nikaia test --filter for the new test and kani_mode_off_writes_the_same_rust: ok; lower-std fixpoint clean; pre-push: 974 passed, 2 failed (a_moving_field_taken_out_of_a_parameter_still_keeps_it prints [1] [2], let_moved_read_again prints 33): move/views output tests, untouched by a change to the cargo kani args only, not mine
Gate: green
Deviation: the Done-when probes, run under plain cargo kani, still need -Z unstable-options --cbmc-args --max-field-sensitivity-array-size 1024; the fix lives in the Kani run's flags, as amendment 4 decided, not in lock.rs or task-block
Found: a SharedMut handed to a detached task through a returning fn is refused: `fn hand(s: SharedMut[(i64, i64)]) -> i64 { return s.get().0 }` `fn made(xs: Vec[i64]) -> SharedMut[(i64, i64)] { if xs.len() > 1 { return SharedMut((xs[0], xs[1])) } return SharedMut((0, 0)) }` `fn main() throws { let s = made([4, 5]); let t = async(detached) fn { hand(s) }; println(f"{t.join()} {made([]).get().0}") }` draws NK1343 "`Shared[Locked<(i64, i64)>]` cannot be sent between threads safely" (made lowers as Rc<Local>); with `pub fn made` it draws NK1343 mismatched types (hand stays Local, made returns Arc<Crossing>); it should print `4 0` (ADR-037: a value that crosses a task is atomic); cause suspected in the sharing analysis (sharing.nika, contracts::sharing union of a call's result with the caller's binding), settled by printing the sharing classes of made and s
Needs:
Changelog: Kani: a harness through a crossing lock's door finishes. The Kani run lets CBMC track heap objects up to 1024 elements, so loops over a lock::Crossing (512 bytes) close (ADR-proof-kani-v1 D4 amendment 4).
Issue: broke I4 (no Needs/Part of line, per the driver's comment); wrong I7: CBMC does not lose task-block's constants on a copy. It does not track any heap object over 64 bytes field by field, and a Crossing is at least 512. Box shapes already verify under the harness's unwind(9) (19 s), and only the door on an Arc needs the limit
Owner:
Comment: #4328 amendment 4 names 128 as the limit; the crossing lock needs 1024 (512 failed for Crossing<String>, 520 bytes). project_drive_kani_field_limit now passes 1024, and the map probe takes 35 s at it, against 27 s at 128; the ADR text may want the figure
Friction: none
Disk freed: 1151 MB (scratch /tmp/i4284.HaqE with its Kani target); cache 1.7G, no new entry over 100 MB; disk 29G free of 252G
Reviewed: 3a7d58d2bcb2cc6c2da2417788a85ae659239a85935255757b53f79a883bf4e7
Pushed: local 3e2be5010e945a16db7380e3e35206cd336901e4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
