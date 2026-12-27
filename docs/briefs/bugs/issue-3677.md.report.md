Result: done
Files: crates/nikaia-compiler/src/check_walks.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/order.rs crates/nikaia-compiler/src/lowered/touch.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/order.nika crates/nikaia-compiler/src/touch.nika crates/nikaia-compiler/src/ty.nika tests/compiler/tests/known/wait_until_waits_beside_the_task_that_writes.nika tests/compiler/tests/known/wait_until_waits_beside_the_task_that_writes.stdout tests/compiler/tests/wait_until_waits_beside_the_task_that_writes.nika tests/compiler/tests/wait_until_waits_beside_the_task_that_writes.stdout
Commit: A wait_until beside the task that writes its lock is no race (ADR-281 D39)
Body: a wait_until door reaches its lock as a read with how "wait" (check_walks_door_on for a local, touch.nika door_at for a parameter, ledger text "lock(n) wait"); verdict_beside lets a write beside it through (Reached::waits_beside), and meeting_status lists it as "allowed: waits". Statements in one line keep their order as before (verdict unchanged), a plain get beside the writer is still NK2104.
Fixes: #3677
Changelog: `wait_until` may wait beside the task that writes its lock: the race check (NK2104) no longer counts it as a read racing that write (ADR-281 D39)
Reviewed: 61dacdc9fece85bf7d63591094e82fc014053c52f33fc718235b5d90073dfb9b
Pushed: local 6887a8148b9eb417e21890ebf08406c14f9579a6
Tests: known test (direct, in-a-task and function forms) drew 3x NK2104 on the unfixed binary 2ed4ca06c, prints 1/1/1 after and was moved by `nikaia test --known`; --both-settings filters wait_until, waits_until, races_, async_ (236), quiet_locks, beside_the_task all green; a plain `get` beside the writer still NK2104; clippy clean; lower-std fixpoint stable; pre-push green incl. expectations (984 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: target/nikaia-project-tests 2.0G kept (limit), / 18G free; no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
