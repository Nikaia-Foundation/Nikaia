Result: done
Body: Already fixed on develop by b70d118ff "A crash nobody took leads its group, and a cancelled moved task is cleaned up before the group ends (ADR-async-v7 D3, D47)" (Fixes #3234), which landed at 09:53 on 2026-12-05, after the #3231 run (3cd3cb27c, 08:50). Before it, the group reported whichever failure it joined first, so pausing_crash's `async boom_later` crash and the cancellation of its sibling `async elsewhere` raced. b70d118ff records the first crash (Group::crash_at in crates/nikaia-std/src/task/group.rs) and puts it first, so `crashed: boom` now leads at every user-pool setting (ADR-async-v7 D47). The same commit changed rt_pool_tasks_borrow_for_a_stretch.stdout's two lines from `a task before it in its group crashed, which cancelled it` to `crashed: boom`. The #3231 run saw `boom` against the old .stdout, the race this commit closed. Two committed tests pin the fix: rt_pool_tasks_borrow_for_a_stretch and async_group_a_moved_crash_leads_at_each_setting. No new test, nothing committed.
Pushed: none
Tests: on target/fast/nikaia built at HEAD a25a2355a: rt_pool_tasks_borrow_for_a_stretch passed 6 of 6 runs (`nikaia test --project tests/compiler --filter rt_pool_tasks_borrow_for_a_stretch`); async_group_a_moved_crash_leads_at_each_setting passed; the test's child program, run directly 25 times at user-pool 1 and 25 at user-pool 2, printed `pausing task crashed: crashed: boom` all 50 times; no fails-before run, since the fix is already on develop (b70d118ff's parent is not built)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the cause was not unknown; it was the group's crash-or-cancel order, which b70d118ff (Fixes #3234) had already made deterministic about half an hour after the #3231 run; the Found also gave the old .stdout line as today's expected one
Owner: none
Comment: #3233 Already fixed on develop by b70d118ff "A crash nobody took leads its group..." (Fixes #3234): the first crash now leads its group (ADR-async-v7 D47), and the .stdout now expects `crashed: boom` at both settings. Passed 6 of 6 test runs and 50 of 50 direct child runs on HEAD a25a2355a. Pinned by rt_pool_tasks_borrow_for_a_stretch and async_group_a_moved_crash_leads_at_each_setting. Can be closed.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.4G, / 8.9G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-06: accepted (already fixed by b70d118ff, Fixes #3234; nothing to commit); #3233 closed.
