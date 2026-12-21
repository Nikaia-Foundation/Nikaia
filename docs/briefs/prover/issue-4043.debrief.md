1. **What cost the most:** the before/after `--bounds` measures (about 5 minutes each for std and logic) and the re-proving `lower-std` cycles. They found 6 proofs lost in `check_fields.nika`, and that cost a whole extra cycle. Second was the logic/rod ledger pair, which turned stale in turn (about 6 turns).
2. **What I looked up:** ADR-prover-graph-v1 §5, which ties removing the D11 rounds to D5; where each round loop lives in `bounds_walk.nika`; and how the before figures are made (a HEAD archive passed with `--sysroot`).
3. **Checks run:** cycle, measures, the field/bound/return test filters, ledgers check/refresh, pre-push, commit dry-run. Wasted: `pre-push` with only step 1 staged (the digest test must fail there), `fmt --check` on `check_core_ops.nika` (HEAD fails it too), and the extra ledger round-trips.
4. **One change that would save the most:** builder.md should say that `commit.nika` puts `lowered.rs` in every commit that touches `lowered/`. A fix and a step that both touch lowered output therefore can't be split without one more full cycle in between.
5. **What the issue lacked:**
   - `rules-gap`: item 3 does not say that ADR §5 keeps the D11/`most_facts` rounds until D5. The order reads as "remove the six rounds" whole.
   - `broke I5`: item 5's "3× on 4 cores" has no reference run and no measure command for the before figure.
   - `knowledge: Ledger and bounds proofs | the returns rounds go on when a round finds more than it assumed; stopping there loses found lengths (check_fields.nika:594).`
6. Traps the next builder will meet:
   - `Fact: Lowering | commit.nika refuses a commit touching lowered/ without lowered.rs, so a fix and a step that both change lowered output share one commit unless a cycle runs between them.`
   - `Fact: Ledger and bounds proofs | packages/logic and packages/logic/rod make each other's ledger stale on every build (#4340); ledgers --check shows only the first 40 lines, all warnings, so run nikaia build --locked in the package to see the error.`
   - `Fact: Core | nikaia fmt --check flags HEAD's check_core_ops.nika and fmt mangles its braces; check fmt on your own hunks only.`
7. For the next builder in this area:
   - `Fact: Ledger and bounds proofs | measure: nikaia lower-std --bounds --asserts (HEAD tree via --sysroot) and nikaia check --bounds packages/logic/src/main.nika, then diff the "bounds in" lines per file.`
   - `Fact: Ledger and bounds proofs | 2026-12-20, e4da43681 vs 535f513f: std 4778/5679 indexes proved both, real 5m04s→5m20s; logic 1384/2810 both, 3m17s→3m25s (timed under load, no callgrind).`
   - `Fact: Ledger and bounds proofs | bounds_walk.nika: bounds_fields (narrowing by meet, BOUNDS_NARROWINGS), bounds_rounds_settled (runs until settled), bounds_returns (kept at count+1 rounds); bump WALK_VERSION in bounds_proven.nika.`
