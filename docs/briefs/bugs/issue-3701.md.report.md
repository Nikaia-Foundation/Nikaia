Result: done
Files: tests/compiler/tests/a_for_over_a_receiver_in_main_waits_for_a_sending_task.nika tests/compiler/tests/a_for_over_a_receiver_in_main_waits_for_a_sending_task.stdout
Commit: tests: a `for` over a receiver in `main` waits for a sending task
Fixes: #3701
Body: The Found's probe (`use std::channel` / `fn main() throws { let (tx, rx) = channel::bounded[i64](2); let w = async(detached) fn { tx.send(1); tx.send(2) }; let mut sum = 0; for x in rx { sum += x }; w.join(); println(f"{sum}") }`) prints 3 on HEAD fc68f74ce, as Part II 12.5 and ADR-wait-order-v1 D1 ask; it was fixed by "A `for` over a channel receiver waits for each value" (the fix for #3538: check_core_stmt_received_walk types the walk as a pausing Seq, emit_stmt_for_walked steps it with `recv().await`). That commit's test walks the receiver inside the task; this test pins the issue's shape, the walk in `main` with a detached sending task.
Pushed: local 026a33c4cce5fe1e1e3aa4e3888d4d2e747b89fe
Tests: new test passes under `nikaia test --both-settings --filter a_for_over_a_receiver_in_main` with $NIKAIA_OLD (HEAD fc68f74ce); no fails-before run: no kept binary predates the fix (all target/bins are after it), the old output NK1343 `no method named iter` is the issue's Found; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 756M, / 43G free)
Reviewed: de5f3af1232e8aa95c43c1341cb5abf4e3fd2b45f018674ff7e498a402cce143
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
