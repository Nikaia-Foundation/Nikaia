Result: done
Files: crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/README.md
Commit: task-block: the tests open turns and regions, so Miri runs their unsafe code
Body: 17 Rust tests in task-block's `mod tests` (the issue orders Rust there) for the turn's region and the regions beside it, items 1-9; the README's test paragraph names them. No defect in the crate was found.
Fixes: #4725
Tests: `sh scripts/check-unsafe-crates.sh crates/unsafe/task-block` exit 0, 47 tests, Miri green under Stacked and Tree Borrows (40 s each, 34 s for Stacked before); all 19 listed functions and drops executed (a print in each, on a scratch copy); native runs on that copy with one line taken out, each failed or crashed in a test: (1) `turn_reset(self.0)` in `Turn::drop`: a_turns_cuts_lie_in_its_region_and_the_next_turn_cuts_there_again and 6 more, `turn_at.set(mark.at)`: an_inner_turns_reset_leaves_the_outer_turns_values, a_turn_left_by_a_panic_gives_its_cuts_back and 3 more; (5) `region_to(regions, k)` in `region` and `give_chunks(0)`: a_region_is_emptied_and_used_again_while_anothers_values_are_read and others, `!(1 << now)`: abort in a_region_that_cuts_go_to_is_not_emptied; (8) `InRegion::drop`: regions_left_by_a_panic_go_back_to_the_one_before and 6 more, `!outer` (SIGSEGV) and `regions.outer = self.0`: an_inner_lives_leaves_a_region_an_outer_one_holds; (9) giving back `chunks` or `parked_chunks` in `Drop for Block`: a_block_dropped_with_its_regions_gives_every_segment_back; 12 more lines of items 1, 2, 3, 5, 6, 7, 8 too; root clippy, fmt and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7 (built): item 9 says Miri reports as a leak what a dropped block leaves over, but with the parked chunks not given back Miri reported only the lost runs (131072 bytes each) and no lost one-segment chunk, which the static segment pool still reaches; so the test compares the spares of a fresh thread with the segments the block held
Friction: none
Disk freed: scratch target deleted; target/nikaia-project-tests 3.5G, 40G free on /, no new cache entry over 100 MB
Reviewed: 47fc1d4c70c52648cb6cb46ce1843db60905af8d4ea71fcaaa350de33bb56f2b
Pushed: local 684da76a15cadbcb6f33579625f8f79450155e5a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
