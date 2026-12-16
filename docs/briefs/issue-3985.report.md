Result: done
Gate: green
Tests: new tests/compiler/tests/a_name_moved_in_one_arm_and_assigned_in_the_other_stays_moved.nika (.stderr NK2105 at `let t = n ?? ...`, the issue's probe) and a_name_moved_in_one_arm_and_assigned_in_both_is_read_again.nika (.stdout `1` / `3`: the moving arm assigns `n` again too, still runs), --both-settings ok; the probe drew NK1343 (rustc "use of moved value: `n`") on the pre-fix binary, probed before the change, no stashed run (shared checkout); --filter coalesce/move/if 195 ok; --filter again/taken/handed/assign/given/part 409 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (rebuild after the second lower-std a no-op); cargo fmt, clippy -D warnings clean
Deviation: none
Found: none
Needs: none
Changelog: A name handed over in one arm of an `if` or `match` whose other arm assigns it is refused with NK2105 when it is read after the choice (was NK1343 in rustc); an assignment revives it only on the path that took it
Issue: fits I1-I13; I7 confirmed: first_read_after (check_takes.nika) took any write between the taking and the read as a new value, whatever arm it stood in
Friction: none
Body: check_takes.nika: first_read_after no longer lets an assignment revive a taken place when the assignment's CheckGive stands in another arm of a choice than the taking (given_on_another_path, choices_apart on the give's and the taking's choices). `gives` is now cleared at the end of data_handed_over_is_used_again instead of in a_part_left_out, which runs before it at a function's end, so the NK2105 walks can read it. A `let` (no CheckGive) revives as before. nikaia.proofs is lower-std's ledger output for the changed functions. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_name_moved_in_one_arm_and_assigned_in_the_other_stays_moved.nika tests/compiler/tests/a_name_moved_in_one_arm_and_assigned_in_the_other_stays_moved.stderr tests/compiler/tests/a_name_moved_in_one_arm_and_assigned_in_both_is_read_again.nika tests/compiler/tests/a_name_moved_in_one_arm_and_assigned_in_both_is_read_again.stdout
Commit: A name moved in one arm and assigned in the other stays moved after the choice
Fixes: #3985
Reviewed: 0027c9a95dcf893f67c297a88ad742a73b2787f0a324aba5cad9c1bcfd2bc148
Pushed: local bba1965bb103f1e06c9d777a7f8eb03c65aebeb2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
