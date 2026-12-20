1. **Most cost:** the CBMC out-of-memory hunt, about 40 turns. Every loop in Kani-mode output ran out of memory. The cause was in `proven-index`, not in the loop contracts: the formatted message of `debug_assert!` in `read`, and `checked_add` beside `unchecked_add` in `add`. Next came working out by hand which invariant spellings Kani accepts. The `for`-binding fact fails "after step".
2. **Looked up:** where the walk lives (`bounding_for` ~12407, `bounding_while` ~9910), the `BoundsProven` and `BoundsAllProven` plumbing, `emit_stmt_for`'s many loop forms, the Kani harness emitter, `kani_asked` in `project.rs`, and the fact that `Span` holds only byte offsets (no FILE:LINE for the emitter). The brief could have named all of these.
3. **Checks run:** `proven-index` unit tests, clippy, the fast build, pre-push, and many scratch `cargo kani` runs. The early whole-harness Kani runs were wasted, because each ran out of memory before I cut the harness down to one `read`.
4. **Change that would save most:** the brief should hand over a minimal Kani harness known to pass (or known to run out of memory) on today's `nikaia-std`. It should also split the issue into about four briefs, one per *To build* item, since one run cannot hold the walk, the plumbing, the emitter, four tests and the Kani runs.
5. **What the issue lacked:**
   - `broke I3`: item 3 asks for `FILE:LINE`, but no data path from the walk or emitter to line numbers exists, and the issue does not say so.
   - `rules-gap`: item 4's `.stderr` needs cargo-kani in the test run, and CI likely lacks it.
   - `broke I5`: no probe showed that Kani-mode output runs CBMC out of memory before any invariant matters.
   - `knowledge: Lowering | a Kani for-loop invariant may not name the for binding; Kani evaluates it at nth(index), past the end on the last step.`
6. **Traps the next builder will meet:**
   - Fact: Lowering | Under cargo kani, a formatted `debug_assert!` message or a `checked_add` beside `unchecked_add` runs CBMC out of memory; `proven-index` uses `proved!` without the message under `cfg(kani)` (870680cf, 2026-12-15).
   - Fact: Core | Every cargo-kani run needs `KANI_HOME=/root/.kani` and `ulimit -v 8000000`, or it takes the machine's memory.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Kani loop invariants: record them in `bounding_for` (~12661) and `bounding_while` (~10070), keyed by the loop's `span.start`, and emit them in `emit_stmt.nika`'s `emit_stmt_for` and its While arm; spelling verified 2026-12-15 on 870680cf: ints as `(x as i128)`, `X#N` as `(on_entry(X) as i128)`, the for turn as `(kani::index as i128)`.
   - Fact: Ledger and bounds proofs | #2721's `any_vec` harness passes under `cargo kani -Z loop-contracts -Z function-contracts` since 870680cf (2026-12-15); before, it ran out of memory.
