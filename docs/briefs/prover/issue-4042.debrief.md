1. **Most cost.** Before compaction, reading the AST, Ledger and trace plumbing to design the scan (`ast.nika`, `bounds_report.rs`, `bounds_frame.nika`, `emit_walk.nika`). After that, the 75-minute callgrind run on `packages/logic` (90 s natively) and pre-push's 974-test expectations run.
2. **Looked up.** The AST variant shapes. How `report_checked` gets `beside` (with no paths). That `bounds_*` files trigger the `WALK_VERSION` raise and re-prove std. How `#4040` dodged that with the `package_plan.nika` name. That the ledger keys free functions as `text::digit_value` and which std entries publish an `ensures`.
3. **Checks run.** lower-std plus fixpoint, `cargo check` and build, both tests (`--both-settings`, then on `$NIKAIA_OLD`), clippy, `bounds_report::` unit tests (0 tests in that module, so wasted), pre-push and callgrind. Pre-push's expectations run was mostly wasted: it was already red on develop for unrelated tests.
4. **One change.** The brief could hand over the trace hook point (`report_checked`, `trace.len() == 2`, `beside: &[&Parsed]`) and a ready callgrind command with `--toggle-collect`. That would have saved most of the reading.
5. **What the issue lacked.**
   - `wrong I3`: it names `bounds_graph.nika`, which forces a `WALK_VERSION` raise and a std re-proof for a change that proves nothing.
   - `rules-gap`: it gives no measure command for the 2 % figure, and a full `packages/logic` bounds run under callgrind takes over an hour.
   - `knowledge: Prover | the trace's file paths for beside files are not available in report_checked, so a port can only be named by its function key.`
6. **Traps:**
   - Fact: Prover | A new compiler module that changes no proof should not be named `bounds_*` or `prove*`: pre-push then demands a `WALK_VERSION` raise and lower-std re-proves std (10+ min).
   - Fact: Lowering | `x ?? null` on a `ref T?` passes the checker but lowers to `(&Option<T>).or_maybe(..)`, a rustc E0277; take `ref T?` in a helper and write `?? return` instead.
   - Fact: Core | pre-push's expectations check fails on develop at 9a3d5de64 (`let_moved_read_again`, `a_moving_field_taken_out_of_a_parameter_still_keeps_it`).
7. **For the next builder (topic Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | The package graph is `crates/nikaia-compiler/src/package_graph.nika` (`bounds_graph`, `bounds_graph_trace`), hooked into `crates/nikaia/src/bounds_report.rs` `report_checked` on one-line traces only.
   - Fact: Ledger and bounds proofs | Measured with `cd packages/logic; valgrind --tool=callgrind nikaia check --bounds --bounds-trace src/sv_sat.nika:606 src/main.nika` (90 s native, about 75 min under callgrind), 2026-12-20 on 9a3d5de64 plus f0f5c266: total 717.6 G Ir, `proven_run` 648.8 G, `bounds_graph` 112 M (0.017 %).
