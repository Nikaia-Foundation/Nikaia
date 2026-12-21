Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_channel_too_large_to_count_is_refused.nika tests/compiler/tests/a_channel_too_large_to_count_is_refused.stderr
Commit: The stream-buffer counts take no unbounded addition, and a channel too large to count is refused (NK2308)
Body: Step 1 on HEAD 2773d0d66: the 12 unproved operations e60aecadb and d379cde17 added are all in buffers.nika: 10 counts summed over recursive calls (assignments_to/assignments_in at 1152-1180, receives_in/receives_in_statement at 1284-1303, #382 a call's result) and the pool sum at 926 (two operations, D13 counter and #797 list element). Sorted as operations with no bound in the code: the counts are now gathered into a list (assignments_into into Vec[Span], receives_into into Vec[bool], true for a let's value, the old weight 1, false the old weight 2) and read as its length, so no addition is left; the pool is stream_pool with checked_add. The pool was a real defect: `channel::bounded(9223372036854775807)` gave `--tethers` "a pool of -9223372036854775805 buffers" and compiled; it is now NK2308 "its capacity and what its receiver holds come to more buffers than a pool can count." buffers.nika went from 40 operations with 27 proved to 27 with 26 proved (the one left, 5675 `index + 1`, is #3284, older). nikaia fmt also reflowed one older unformatted line in walked_statement (2515). The proofs ledger's diff is lower-std's own rewrite (questions no longer asked dropped).
Fixes: #3025
Tests: new tests/compiler/tests/a_channel_too_large_to_count_is_refused (fails on $NIKAIA_OLD 2773d0d66: it compiles and runs, printing `a`); every tests/compiler test using io::lines plus a_channel_received_by_its_sender_is_refused, tethers_name_a_streams_pool, tethers_name_each_counting_step, --both-settings: 42 passed; lower-std fixpoint clean; pre-push green; lower-std --bounds --asserts + proved.nika: operations 1825/2761 (66.1 %) before, 1824/2748 (66.4 %) after, indexes 3740/4728 to 3741/4729, no new reason group
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Stream buffers: the pool of a stream loop that sends on a channel is summed with checked additions, and a channel whose capacity makes it pass an i64 is refused (NK2308) instead of counted as a negative pool; the counts behind ADR-stream-buffers-v1 D5's in-order step are list lengths, which the prover proves.
Issue: wrong I7: the figure the issue asks to win back already holds at HEAD 2773d0d66 before this change (lower-std --bounds --asserts, scripts/proved.nika: 1825/2761 operations, 66.1 %, from prover commits since c974f359), so Done when measures other work too
Fact: Prover | 2026-12-06 HEAD 2773d0d66: lower-std --bounds --asserts takes 3m36s real on a warm tree; proved.nika 3740/4728 indexes 79.1 %, 1825/2761 operations 66.1 %
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 46G free, no new cache entry over 100 MB
Reviewed: 102b77ef9e81f0f8c6ce605fc14eefb7305409dff15053b234aa3201bfd9eb87
Pushed: local c07b8fb0a40918188e3eb055a20038df97c8d97a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
