1. **Most turns:** working out whether the issue's tree still exists. HEAD already had develop and four of the queues merged, so I had to compare queue refs, search old lowered lines, diff `bounds_derived.nika` across branches and run a `lower-std` fixpoint check before I could judge it not reproducible.
2. **Looked up:** where `??` is written out (`emit_core_coalesce` in `emit_core_flow.nika`) and its link to the checker's `lent_coalesces`; ADR-views-v5 D18 (a `let mut` of an element is a view that writes through); and that `scripts/probe.nika --file` refuses scratchpad paths.
3. **Checks:** the queue ahead/behind counts, `lower-std` (unchanged), probes a–k on the current binary, the new test in both settings, and `pre-push`. Wasted: the first `lower-std` run, whose filter hid its "unchanged" output, and the `probe.nika --file` call.
4. **One change:** have the driver write into the brief whether the issue's failing line still fails at HEAD (grep the named lowered line at HEAD). That would have settled step 1 in one turn.
5. **What the issue lacked:**
   - `wrong I7`: the cause pointed at "most likely the type rules of queue/async", but HEAD contains queue/async and lowers the line with `.as_ref()`.
   - `broke I5`: the probe was a merge recipe with no commit of the tree that failed, so it can't be rerun once the queues move.
   - `knowledge: Probes | a mutated let mut of a non-Copy element of a ref list reaches rustc (NK1343), checked or proved; probe with a mut parameter to see the write-through D18 means.`
6. Fact: Probes | `scripts/probe.nika --file` accepts only a path below the working directory; for a scratchpad probe, run `target/fast/nikaia run F.nika` in the scratchpad instead.
   Fact: Core | To see whether an integration defect survives, grep the quoted lowered line at HEAD and run `lower-std` (an "unchanged" fixpoint) before merging any queue.
7. Fact: Lowering | `??` with a jumping fallback is written in `emit_core_coalesce` (`emit_core_flow.nika`); `.as_ref()` comes only from the checker's `lent_coalesces`, and without it the read gets a `*` and moves (HEAD 3e123019a, 2026-12-15).
   Fact: Lowering | the line `let report = reports[k] ?? { break }` at `bounds_derived.rs:247` lowers as `proven::read(..).as_ref()` at HEAD 3e123019a, with `lower-std` unchanged (2026-12-15).
