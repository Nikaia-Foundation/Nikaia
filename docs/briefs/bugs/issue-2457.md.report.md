Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/cexport_node.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_narrow.rs crates/nikaia-std/src/compiler/lowered/check_widen.rs crates/nikaia-std/src/compiler/lowered/check_words.rs crates/nikaia-std/src/compiler/lowered/ledger.rs crates/nikaia-std/src/compiler/lowered/migrate_views3.rs crates/nikaia-std/src/compiler/lowered/parse_numbers.rs crates/nikaia-std/src/compiler/lowered/specbook.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/text_float.rs tests/compiler/nikaia.proofs tests/compiler/tests/a_perfect_hash_table_build_keeps_its_proofs.bounds tests/compiler/tests/a_counter_set_past_an_inner_scan_keeps_its_indexes_proved.nika tests/compiler/tests/a_counter_set_past_an_inner_scan_keeps_its_indexes_proved.stdout tests/compiler/tests/a_counter_set_past_an_inner_scan_keeps_its_indexes_proved.bounds
Commit: bounds: a scan's local leaves by its bounds, and an if keeps a counter's hull, so an outer counter set past an inner scan keeps its indexes proved (#2457)
Body: bounds_walk.nika: bounding_leave solves an equality that counts the local once (j - 1 == i#4), else bounding_leave_by_bounds pairs its lower and upper bounds (Fourier-Motzkin, at most 32 pairs); bounding_hull_join keeps the halves of an equality one branch holds that the other proves (i <= j + 2, i >= j + 1); bounding_if_leaves snapshots a changed counter before both branches (start == i#k), which both ends then share. Lowered std proves more indexes and adds (14 compiler, 2 runtime lowered files, only checked to proven::); a_perfect_hash_table_build_keeps_its_proofs.bounds gains the true derived preconditions buckets < n, buckets < keys.len().
Fixes: #2457
Tests: issue probe 2 indexes 2 proved (0 of 2 on c670e4a3c); new test a_counter_set_past_an_inner_scan_keeps_its_indexes_proved green at --both-settings, failed on c670e4a3c (5 indexes, 2 proved: bs[j] lines 14, 20 and bs[i] line 60 checked); a_perfect_hash_table_build_keeps_its_proofs green; all 186 tests/compiler .bounds compared against check --bounds, only that one differed; nikaia test --std --filter bound 6 passed; lower-std fixpoint; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds: a counter set past an inner scan (if bs[j] == 39 { i = j + 2 } else { i = j + 1 }) keeps its loop invariant, so the scan's indexes are proved; a block's local leaves by its bounds where no equality pins it, and an if that sets a name on both branches keeps their hull.
Issue: wrong I7: the plain i = j + 1 shape was not proved either (1 index 0 proved on c670e4a3c); the cause was bounding_leave forgetting a local shifted by j += 1 with no equality, plus bounding_if_join dropping the counter's facts (each branch snapshots i under its own i#k, and two differing equalities kept nothing), not bounding_loop_invariant
Owner: none
Comment: none
Friction: a negative literal match arm is refused by the parser: match count { 1 => a, -1 => b, else => {} } gives "Expected `}` here, but found `-`"; written as an if chain instead, no spec section found that settles negative literal patterns
Disk freed: none (cache 2.9G kept, 12G free on /; no entry over 100 MB created in this run)
Reviewed: fc8a209d9f9c5694149ca49714f38211892ec986d18091f84df746fee2296d10
Pushed: local 47a26173028e7b8a1996f17f14490a0f4924c531
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
