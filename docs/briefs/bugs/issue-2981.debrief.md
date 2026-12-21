1. **Most turns:** following the gated-group lowering by hand: `Waiting`, `Rest`, `ChildHandle` drop, `settled_after`, and which emit function writes which `?`. Second was a `tail -f` wait loop that timed out and had to be killed.
2. **Looked up:** I looked up ADR-async-v7 D21 (lines 499-520) to confirm it. I also had to find where joins are written (`emit_async_joined_waited`, `emit_async_pause` in `emit_core_args.nika`) and where failures are carried (`ChildHandle::drop`, then `group.unread`, then "and then:"). Also two syntax slips in my probe: there is no `error X {}` form (it is `enum` plus `impl Error`), and `time::sleep` needs `use std::time`.
3. **Checks:**
   - Useful: the probe matrix on the old binary (5 shapes) caught the main-line shape before any build. Also useful: one build cycle, the new test run on the old and new binaries, `--filter async` (201 passed), clippy, both formatters and pre-push.
   - Wasted: `cargo test -p nikaia-std --lib task::` matched 0 tests, so it proved nothing.
4. **Change that would save the most:** the issue, or a facts topic, should name the emit function for each join form (operand, tuple, binding, main-line pause), along with the runtime type each one goes through. That would have saved about a third of the run.
5. **What the issue lacked:**
   - `knowledge: Lowering | A failing join in a gated group leaves through `?` in emit_core_args.nika (`emit_async_joined_waited` for joins, `emit_async_pause` for main-line calls), and the `Rest` cells dropped there cancel tasks still pending.`
   - `rules-gap` | The issue named only the tuple form. The other shapes that fail (separate bindings, a main-line call after a statement task) and the operand shape that already worked (#2967) are no item of I1-I13.
6. Fact: Core | `cargo test -p nikaia-std --lib task::` runs 0 tests; the std task runtime is tested only through `tests/compiler` programs.
   Fact: Lowering | A gated group's tasks are weak `Member` cells in `Waiting` (task/gate.rs); to wait for them, pump `pump_waiting` until no cell is queued or running.
7. Fact: none
