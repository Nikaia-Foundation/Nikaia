1. **Most cost:** finding the root gap. The finding walk (`bounds_found`) never received the other files' found returns, and `bounds_returns` overwrote `context.returns` in 4 places. I only found this by tracing the 1-, 2- and 3-file probes. After that, the slow slip-catching: a plain `nikaia check` of the three compiler `.nika` files takes about 6 minutes per round. Three rebuild cycles followed, one of them only because pre-push asked for a `WALK_VERSION` raise at the very end.
2. **Looked up:** what ADR-prover-graph-v1 D3/D4 ask for. The shape of `BoundsReturns` and `BoundsBeside` (names). The key format of returns (`name#field`, `Owner.method`). Where the per-file finding loop lives (`panics.rs::infer`) and where `bounds_package_handed` lives. Also that `Range` is Copy.
3. **Checks run:**
   - The probes on the old binary.
   - The two new tests.
   - 34 multi-file bounds tests.
   - `packages/logic --bounds`, old and new.
   - clippy, pre-push twice, the commit dry-run.
   - Wasted: the 6-minute `nikaia check`, which `lower-std` would have caught in seconds, and a cold, niced first `logic` timing.
4. **Best change:** tell builders that a change to `bounds_walk.nika`, `bounds_proven.nika` or `bounds.rs` needs a `WALK_VERSION` raise (x or y) before the first build. That one line would have saved a whole cycle.
5. **What the issue lacked:**
   - `broke I5`: no probe; the a→b→c shape and its output today were left for the builder to find.
   - `wrong I7`: item 2 presents removing a refuted precondition as new work, but the current waves already do it.
   - `rules-gap`: no size limit. Items 3 and 4 each rewrite the whole proof driver, which is too much for one run.
   - `knowledge: Lowering | bounds_found only saw the file's own found returns; the across returns reached the proofs, not the finding walk`.
6. **Facts:**
   - `Fact: Ledger and bounds proofs | a change to a walk file (bounds_walk/bounds_proven.nika, nikaia/src/bounds.rs) must raise WALK_VERSION in bounds_proven.nika (x for less or unsound, y for more), else pre-push walk-version fails.`
   - `Fact: Core | nikaia check on a large compiler .nika takes minutes; catch .nika slips with the cycle's first lower-std instead.`
   - `Fact: Ledger and bounds proofs | a_rejected_loop_guess_leaves_no_entry, a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again fail at 4253ab671, before 70ac34d8.`
7. **Work area:**
   - `Fact: Ledger and bounds proofs | the cross-file worklist: panics.rs::infer loop, package_plan.nika bounds_package_wake/_reads/bounds_found_meet, BOUNDS_NARROWINGS = 4 (70ac34d8).`
   - `Fact: Ledger and bounds proofs | measure: target/fast/nikaia check --bounds packages/logic/src/main.nika; at 70ac34d8 (2026-12-20) 1263/2572 indexes and 782/1429 operations proved (1257 and 782 at 4253ab671); warm wall time 88 s vs 100 s, callgrind not measured.`
   - `Fact: Ledger and bounds proofs | left of #4043: the rounds (bounds_rounds, fields_round, the returns rounds, derived_waves), proven_opened and the second walk in bounds_report.rs unproved, and the callgrind before/after.`
