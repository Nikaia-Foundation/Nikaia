Result: done
Files: tests/compiler/tests/a_set_built_in_a_task_counts_against_its_budget_under_run.nika
Commit: tests: a task-budget test starts its task before main sends, for the wait order (ADR-wait-order-v1 D2)
Body: #3532 already rewrote the 18 runtime tests the check refused; one more was left: the child program `a_set_built_in_a_task_counts_against_its_budget_under_run` writes did `tx.send(1)` in `main` while holding `rx`, then handed `rx` to the task, which NK2720 refuses (`main` waits on room in `tx` while it holds `rx`). The rewrite starts the task first and sends after (D8's first way out: no end held across the wait; `tx` ends at the send, so it is not held at the join); the test still checks the budget crash, `.stdout` unchanged. examples/, packages/, scripts/, guide/, website/ hold no channel program; the spec's one NK2720 block is the intended refused diamond.
Fixes: #3533
Tests: nikaia test --project tests/compiler with filters channel/async/send/race/task/reply: 396 passed, 1 failed before the rewrite (this test, NK2720 in its child), passes after; the 16 other tests using channels whose names those filters miss: 17 passed; tests/language 404 passed; nikaia check examples/http ok; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: To build item 1 points at #3532's list, but #3532 had already rewritten every program on it; the one test left (it builds its channel program as a string at run time) was not on any list
Friction: none
Disk freed: 0 (cache 541M kept, / 49G free); no new entry over 100 MB
Reviewed: 9a2db01500582c262c45742e0a55e45b3f83ff74455be098c1d0ad1b7acf6469
Pushed: local eafb6f5307693f00e898395c68b8803ebdf4b210
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
