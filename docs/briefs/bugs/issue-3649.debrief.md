1. **Most cost:** tracing how a Rust panic line becomes a `.nika` line. That took about 10 turns across `abort.rs`, `abort_lines.nika`, `emit_needs.nika`, `emit_out.nika` and `modules.nika`. Second was the build cycle: `lower-std` changed lowered files, so I needed a second build for the fixpoint. Third, `nikaia fmt` rewrote the whole file, and I had to rebuild it from HEAD plus my one change.
2. **What the brief could have handed me:** that the table is keyed by generated Rust line, that the first recorded entry on a line wins, and that lookup is exact match (a line with no row falls back to Rust's own message). Also that the emitter has no expression spans, only statement and item spans.
3. **Checks:**
   - **Useful:** the probe on the old binary (it gave the fails-before lines), `nikaia lower` to read the one-line chain, the fixpoint cycle, the test filters, clippy, and pre-push with the expectations step.
   - **Partly wasted:** the `find` for the build's `main.rs` (it found nothing), and running `nikaia fmt` on a file that still has the pre-#2976 layout.
4. **One change:** a facts line on how a stop's line is chosen (below). It would have cut the tracing to one or two turns.
5. **What the issue lacked:**
   - `knowledge: Core | A stop's .nika line comes from __NIKAIA_PLACES: one row per generated Rust line, the first entry the emitter recorded there, exact lookup.`
   - `rules-gap: the issue did not say where the line mapping lives (emit_needs_abort_rows), only which pass fuses.`
   - The #595 probe was named only by its line (27), not given as a snippet. `broke I5`: there was no probe for the second fusion.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia fmt on emit_core_calls.nika rewrites about 1,400 lines of the pre-#2976 shape; rebuild the file from git show HEAD:file plus your hunk instead of reverting fmt's diff.`
   - `Fact: Lowering | A change to emitted text that std or the compiler uses (fused chains) changes about 17 lowered files and nikaia.proofs; plan the second build of the fixpoint.`
7. **Same work area:**
   - `Fact: Lowering | Rows of the abort table: emit_needs_abort_rows (emit_needs.nika); entries come from EmitOut.record (statements and items only); lookup in runtime/abort_lines.nika.`
   - `Fact: Lowering | After 8125601b (2026-12-19), emit_list_steps puts each map or filter lambda after the first on its own generated line; a consumer after the steps (sum) still shares the last lambda's line.`
