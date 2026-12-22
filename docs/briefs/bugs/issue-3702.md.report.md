Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/wait_order.rs crates/nikaia-compiler/src/wait_order.nika tests/compiler/tests/a_channel_of_requests_holding_a_sender_is_refused.stderr tests/compiler/tests/a_channel_received_by_its_sender_is_refused.stderr tests/compiler/tests/a_channel_that_carries_a_channel_end_is_refused.stderr tests/compiler/tests/a_crawler_feeding_its_own_queue_by_try_send_is_refused.stderr tests/compiler/tests/a_crawler_feeding_its_own_queue_is_refused.stderr
Commit: NK2720: a task waiting on the one channel it sends on is shown the local frontier and a collector, not try_send (ADR-wait-order-v1 D5)
Body: wait_order_report_cycle sorts out a cycle of one task on one channel (every wait on that channel's data or room): its NK2720 gets a note that such a task owes the channel its data, so `send` and `try_send` both hang (D5), and the help names the two ways out of D5 (a local frontier, a collector task that holds the only sender) and then drop-the-end; merge, join, try_send and own-task are left out, since none fits one channel in one task. Cycles across several tasks or channels (a ring) keep the old list. Re-blessed: both crawler tests plus a_channel_received_by_its_sender_is_refused, a_channel_of_requests_holding_a_sender_is_refused, a_channel_that_carries_a_channel_end_is_refused (all the same one-task self-feeding shape).
Fixes: #3702
Pushed: local f870b74847641b8dcbbe5d95956d531cd3ef8e58
Tests: the 9 tests/compiler NK2720 tests (--filter each) pass; 5 re-blessed .stderr fail on $NIKAIA_OLD by their diff (old help with try_send); a_wait_cycle_between_two_tasks_is_refused, a_producer_and_collector_in_one_task_is_refused, a_diamond_of_two_channels_is_refused, async_two_sends_on_one_sender_meet unchanged and still name try_send; pre-push green incl. expectations (984 tests) and warnings; lower-std fixpoint clean; no Rust changed by hand.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK2720 on a task that sends on the channel it waits on (a crawler feeding its own queue) no longer suggests `try_send`; it names a local frontier or a collector task holding the only sender (ADR-wait-order-v1 D5).
Issue: complete
Friction: none
Disk freed: none (cache 2.0G, 18G free, no new cache entry over 100 MB)
Reviewed: e2f874c57f5e7da9ff7ac1e4f2395e04e7ad14cc61ad382329e627d656aff16d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
