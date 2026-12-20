Result: partial
Files: crates/unsafe/task-block/src/lib.rs tests/compiler/tests/a_tree_cut_in_a_turn_is_counted_in_the_tally.nika tests/compiler/tests/a_tree_cut_in_a_turn_is_counted_in_the_tally.stdout
Commit: task-block: a turn cut is counted in the block, ends on a grain and keeps no last mark (binary-trees 55.5 -> 48.1 Ir a node)
Body: The region's cuts and growths are counted in the block (turn_cuts beside turn_bytes) and taken into the thread's TALLY where the block leaves its thread (enter, outside, Entered's drop), where a turn ends with cuts or bytes since, and where mem::allocations or mem::usage is read (ADR-400 D1, D2 unchanged): a cut touches no thread-local. Every turn cut ends on an 8-byte GRAIN, so a cut aligned to 8 or less needs no rounding. The last cut is the one ending at turn_at, at or above turn_floor, which a mark sets, so a cut stores no turn_last. take_quick masks its page index (current < PAGES), whose bounds-check panic made every inlined cut keep the built value on the stack for unwinding. A free beyond the current segment first tries the parked segment the last one found (a self-checked hint) before the hash look-up. Counted with game.nika -- binary-trees at 49246929f plus this change: 55.5 -> 51.7 (tally, grain) -> 49.7 (mask) -> 49.0 (hint) -> 48.1 (no last mark) Ir a node; Rust #5 43.3. Rust in an existing unsafe crate, no new feature (for #557 / #125).
Part: #3859
Pushed: local 666f6f5343ce3aedf4449ba7aaf130ed92cdc95f
Tests: cargo test -p task-block 30 passed; nikaia test --both-settings --project tests/compiler, filters turn_region mem_ requests_no_memory over_budget over_its_block a_tree a_local_tree grows a_list_grown a_text_pushed a_supervised_cache main_keeps_a_list turn_place copy_no_line copies_no_line copied lock_update error_a_site budget: all ok; new a_tree_cut_in_a_turn_is_counted_in_the_tally ok (a guard of the lazy tally, passes on HEAD too); clippy -p task-block, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Cheaper boxes in a loop turn | A box cut from a loop turn's region is now counted in the task's block instead of the thread's tally, needs no alignment rounding and keeps no last-cut mark: binary-trees does 14 % less work a node (55.5 -> 48.1 instructions, 1.11x Rust #5 instead of 1.28x).
Issue: complete
Friction: none
Reviewed: 69b8bc4dd0ee130eac96f1c4b1f72024fd81dfad2155f9f0ec92717dd8a7f2ab
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
