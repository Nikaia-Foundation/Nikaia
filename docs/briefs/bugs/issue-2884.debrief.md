1. **Most turns:** tracing the read path. That meant the emitter's `joined`/`alone` split, `facts.async_shared`, the `Read` waiter that unwinds `WaitCancelled`, and where `resume_unwind` comes from. I then had to find where the checker counts task errors (`check_core_task_walked`, then `check_core_async_fails`) and where inference happens (`throws.nika` `thrown_in_block`). A stale NK2402 warning in the scratch probe also cost turns: it came from that directory's earlier `nikaia.contracts`, not from my change.
2. **Looked up:** ADR-async-v7 D8, D22 and D41, which say who receives the failure, when a fallback runs, and how a cancelled waiter's read throws. Also the D41 site in `task/group.rs` (`cancelled_waiter`) and the `names.nika` helpers `diamond_waiters` and `diamond_starts_a_task`. The brief could have named all of these.
3. **Checks run:** the probe, the new test under `--both-settings`, the async test programs (199 passed), the fails-before run on `$NIKAIA_OLD`, `lower-std` to its fixpoint, clippy, fmt and pre-push. Wasted: `cargo test -p nikaia-std --lib task::` ran 0 tests, because that module has none.
4. **One change to save the most:** the issue should name the file and function of each site (runtime, emitter, checker, inference), as D41's fix did, and its expected .stdout should come from reasoning that checks D22.
5. **What the issue lacked:**
   - `wrong I5`: the expected .stdout had "b's fallback: bad", which contradicts D22 step 3 and was not a reference run.
   - `wrong I7`: To-build step 1 (NK1343) was already fixed on develop.
   - `knowledge: Core | scripts/probe.nika refuses a snippet in the scratchpad; run target/fast/nikaia on it directly.`
6. **Traps for the next builder:**
   - `Fact: Core | A probe directory reused across runs keeps its nikaia.contracts, which can raise warnings (NK2402) that the test project does not show; use a fresh directory.`
   - `Fact: Core | cargo test -p nikaia-std --lib task:: runs 0 tests; the task runtime is tested only through tests/compiler async programs (nikaia test --project tests/compiler --filter async).`
7. **Work area facts:**
   - `Fact: Async runtime | A task's failure read by the main line goes through task::Read (crates/nikaia-std/src/task/group.rs); Read::here() returns Err(Abandoned) where a task's waiter unwinds, and the emitter (emit_core_args.nika, near line 4013) writes .here() only for the main line's wait.`
   - `Fact: Async runtime | The checker records reads that D43 counts in facts.async_received (check_core_stmt.nika check_async_block, from names.nika received_reads) and counts task::Abandoned in check_core_task_walked; 2026-12-05, commit 9f7dc626.`
