1. **Cost:** waiting on re-proofs. `lower-std` ran three times at 4 to 6 minutes each, the ledger refresh took 366 s for `packages/logic` alone, and pre-push took over 10 minutes and ran twice because my first call had too short a limit. In turns, the trace of the count change (To build 1) cost the most.
2. **Looked up:** ADR-prover-walk-v1 D7 (32 nearest facts, 48 on the second ask), `bounding_fits_asked`, the #1516 rule for counters set back, and the work gate's commands (in the script's header).
3. **Checks:** yaml tests, `--filter a_counter_` and `bound`, both new programs on the old binary, fixpoint, ledgers, work gate, fmt, pre-push. Wasted: the stopped pre-push. Of little use: the old binary's work log, since it read ledgers I had already refreshed. Clippy was not run, as I wrote no Rust by hand.
4. **One change:** `builder.md` should say to run pre-push in the background with `timeout: 3600000` when ledgers are staged.
5. **Issue:**
   - `wrong I7`: the bounding rule already existed (#1516); the operation was asked with too few facts.
   - `wrong I7`: `bounds.stdout` was last written in bf796b19f4, not 2d9535a06f.
   - `rules-gap`: tracing a count change needs an old binary, and none from before 2026-12-24 was kept.
6. **Traps:**
   - Fact: Core | Pre-push with staged `nikaia.proofs` files builds packages for over 10 minutes, so run it in the background with `timeout: 3600000`.
   - Fact: Core | A test program whose `main` calls `println` needs `fn main() throws`, else NK2605.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | An open operation is asked again with the 48 nearest facts in `bounding_fits_asked` (`bounds_walk.nika`), as an index is (d0a0d2e962, 2026-12-24, walk version 44.0).
   - Fact: Ledger and bounds proofs | When a rule exists but a site stays `checked`, compare asked with connected facts in `--bounds-trace` first: yaml line 2249 had 34 of 44 asked (30915d5ae5, 2026-12-24).
   - Fact: Ledger and bounds proofs | Measure work with `NIKAIA_WORK_LOG=$PWD/target/work.log nikaia run scripts/ledgers.nika -- --check --exe $PWD/target/fast/nikaia`, then `scripts/workgate.nika`: 179,260 walks and 490,777 asks, green (d0a0d2e962, 2026-12-24).
   - Fact: Ledger and bounds proofs | `an_inner_loop_counter_keeps_its_outer_bounds` was already red on 30915d5ae5 (2026-12-24); it broke within e0ea94293a..925d9493db.
