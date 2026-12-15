Result: done
Files: crates/nikaia-std/src/compiler/prover_loops.nika crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/prover_loops.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/an_inner_loop_that_returns_keeps_the_outer_interval.nika tests/compiler/tests/an_inner_loop_that_returns_keeps_the_outer_interval.stdout tests/compiler/tests/an_inner_loop_that_returns_keeps_the_outer_interval.bounds tests/compiler/tests/a_whole_number_handed_to_a_call_has_no_length.nika tests/compiler/tests/a_whole_number_handed_to_a_call_has_no_length.stdout tests/compiler/tests/a_whole_number_handed_to_a_call_has_no_length.bounds
Commit: A return in an inner loop is an exit of the outer loop's turn
Body: Two causes kept the outer loop's record from being built. (1) prover_loops.nika loop_block refused any inner for/while whose body leaves (leaves_stmt): now only its condition or iterable is checked up front, loop_inner_while follows the body and pushes the inner return ends to the outer ends, and leaves_stmt is asked only where the inner walk is not followed. (2) bounds_walk.nika bounding_while_proposals put tag.len() into the loop state for a whole number tag handed to simd::splat (an unknown callee counts as changing a length, changed_by); the inner for's iterable then "changed a length", the inner walk was refused, and the return voided the record. A name in entry.ints is now never a list there. One commit, since lowered.rs's digest names both lowered files. The std ledgers (nikaia.proofs) re-proved with the change.
Fixes: #3690
Changelog: A return in an inner for or while is an exit of the outer loop's turn, so the outer loop keeps its record and its candidates; a whole number handed to an unknown callee is no list whose length a loop changes (ADR-prover-loops-v1 D1, D5, #3690)
Pushed: local 53585f50e8c8d732081b2dbcdb948e43b76171e4
Tests: an_inner_loop_that_returns_keeps_the_outer_interval (issue probe, its 0..<xs.len() form, an inner while, the map probe loop as a method, a negative case where the inner loop sets stride to an item: checked) and a_whole_number_handed_to_a_call_has_no_length (the bench's simd::splat(tag) shape) new, both FAILED on NIKAIA_OLD (every stride + 16 checked), pass --both-settings; nikaia test --filter loop 129 passed; a_loop_that_masks_a_value_keeps_its_interval ok; pre-push green incl. expectations (827 tests); clippy -p nikaia-std clean; benches/map/reference.nika --bounds: lines 160, 216, 242 stride + 16 all proved (126 of 154 operations, was 124)
Gate: green
Deviation: To build 2 (for-loop proposals in bounding_loop_proposals) not built: not needed, the outer loops here are while loops
Found: none
Needs: none
Issue: broke I7: the traced cause was half of it; the bench's shape also needed the bounds walk not to read simd::splat(tag) as changing tag's length (bounding_while_proposals), which the probe without simd does not show
Owner: none
Comment: #3605 the two remaining checked stride + 16 in benches/map/reference.nika (lines 216, 242) are proved with the fix for #3690
Friction: none
Disk freed: none (target/nikaia-project-tests 6.3G, disk 29G free of 252G, no new cache entry over 100 MB)
Reviewed: 02b06d4e4db6acfec53c23ebf2f1c49d272d76adf878191792d8be104dd581ba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
