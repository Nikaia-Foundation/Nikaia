Result: done
Files: crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/src/boxed.rs
Commit: task-block: a box built in the block or a turn is cut without a call, inlined where it is built (binary-trees 76.4 -> 55.9 Ir a node)
Body: Where::quick takes a cut from the open turn's space or the current page with no call (Block::bump_quick, Block::take_quick; a turn cut with no turn open goes to the page, as bump_slow did), and Boxed::at is #[inline(always)]: its fast path is a bump, the tally and two stores, inlined into the builder; the allocator's path (full block, no task, a fresh chunk) is Boxed::allocated_slowly, cold and out of line, so the value lives across no call and the fast path keeps no frame. A cut is aligned by its offset alone: the turn space, chunks and segments are aligned to a page at least, and align <= PAGE (debug_assert), so `(base + at).next_multiple_of(align) - base` became `at.next_multiple_of(align)` (bump, take; take_slow's fresh page is its base). Rust in an existing unsafe crate, no new feature (for #557 / #125).
Fixes: #3560
Pushed: local ce01907d0039f51717141297860de15c5eeb7362
Tests: callgrind of benches/game/binary-trees/main.nika at depth 16 (game.nika's manifest, x86-64-v3, overflow-checks off, 14,985,898 nodes): 1,145,070,299 Ir at babd329c0 (76.4 a node) -> 926,797,330 with the call-less cut (61.8) -> 837,776,164 with at inlined (55.9, -27 %); Rust #5 648,583,222 (43.3), so the ratio goes 1.77 -> 1.29; same output. cargo test (task-block, debug asserts on) 30 passed; clippy -D warnings and fmt --check clean in crates/unsafe/task-block; tests/compiler --both-settings with $NIKAIA_OLD against the working tree's std: turn_* (32), a_boxed_variant_is_opened_taken_lent_and_changed, a_long_task_reuses_what_it_frees, a_placed_collection_grows_where_it_lives, a_task_holding_more_than_a_segment_runs_on, a_task_over_its_block_ends_over_budget, a_growing_call_is_told_the_place_of_its_collection, a_task_reading_past_its_block_into_a_text_ends_over_budget all pass; cargo build --profile fast -p nikaia clean; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Faster boxes in a task's block | A box of a recursive type built in the task's block or a loop turn's region is now a bump and a store inlined where it is built, with no call: binary-trees does 27 % less work a node (76.4 -> 55.9 instructions, 1.29x Rust #5 instead of 1.77x).
Issue: wrong I7: give_chained is 3.2 % of today's count (385k calls, only the stretch and long-lived trees, built where no turn is open), not 18 %, and the box's drop is not paid by the loop's trees at all: since ADR-327 D18 (7f656dca8, 2026-12-10, after the issue's 0.0.1685 count) they are bumped in the turn region and given back whole, so the issue's 144.4 a node was 76.4 before this run
Owner: none
Comment: #3560 Counted at depth 16 (14,985,898 nodes, callgrind, x86-64-v3): 76.4 Ir a node before this run (D18's turn region already took it from 144.4), Rust #5 43.3. Boxed::at::<Turn> was 41.8 a node: a frame (push/pop, the value spilled for the unwinding of full()), the TLS block, an alignment by the base address, the bump, turn_last, turn_bytes, the ADR-400 tally and the match on the allocator's Result; a bump allocator takes only the bump and the store. The drop costs the loop's trees nothing (given back with the turn); give_chained (70 Ir a call) and deallocate (63) are paid only by the stretch and long-lived trees, 3.9 a node on average. The fix: a call-less cut and Boxed::at inlined, 55.9 a node (1.29x). What is left of the 12.6 a node over Rust: the tally (4), turn_last and turn_bytes (2), the TLS block (3), bottom_up's own frame and the unwinding spills of the first child (about 8), and the chain's frees of the two trees built where no turn is open (3.9).
Friction: none
Disk freed: scratch build only (1.1M); target/nikaia-project-tests 2.1G, 6.7G free, no new cache entry over 100 MB
Reviewed: d4194520802f5261e99f65cf8594d5630e7a2f3699c8848dfba21102ac235b1d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
