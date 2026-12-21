1. **What cost the most.** Traces. Each `lower-std --bounds --bounds-trace FILE:LINE` is a whole walk (about 3 to 4 min). Running three in parallel was OOM-killed twice, and a `check --bounds-trace` on one compiler file took 6m44s. Second: the first fix made `packages/logic` 3.4x slower, which cost two more re-proving cycles (about 15 min each).
2. **What I looked up.** ADR-prover-walk-v1 D11/D13 (every `len()` is capped), ADR-361 D13/D9, ADR-prover-found-facts-v1 D4/D11. Also where `len()` becomes a term (`bounding_lin` → `bounding_length` in `bounds_walk.nika`), and that `bounding_known` adds every `walk.axioms` entry to every question.
3. **Checks run.** Reduced probes with `check --bounds` (fast, the most useful), interleaved timings of the binaries, the touched `.bounds` tests, clippy, pre-push, and the fixpoint. Wasted:
   - the single-file `check --bounds-trace`;
   - the first touched-test run, whose `tail -40` cut off the failures;
   - the comparison of the first cycle's `lower-std` times, cached against cold.
4. **One change.** Tell the builder to compare the walk's cost old against new on `packages/logic` (`check --bounds`, about 45 s) right after the first cycle. That would have caught the per-question axiom cost an hour earlier.
5. **What the issue lacked.**
   - `rules-gap`: no rule asks an issue to give how much each trace costs, or to cap a sample at what the tools allow; 45 whole-walk traces don't fit one run.
   - `knowledge: Prover | lower-std --bounds-trace traces one line per run and costs a whole walk (about 3 min); more than two in parallel run out of memory.`
   - `knowledge: Prover | every entry of walk.axioms joins every question, so a fact made per reading must go into a map keyed by variable, not into axioms.`
6. Traps the next builder will meet too:
   - Fact: Prover | `bounding_known` adds all of `walk.axioms` (and the unsized `floors`) to every question; a name minted per reading that goes there slows the walk linearly (logic check 44 s → 159 s), so keep its bounds in `BoundsWalk.unnamed`.
   - Fact: Prover | the counter reason (`binding_reason`) matches a name, not a binding, so a `--bounds` "counter the loop on line L" row may name the loop of a different variable with the same name.
   - Fact: Core | a proven add over a proven read lowers as nested `unsafe`, which clippy refuses as `unused_unsafe` (now allowed on the compiler module in `lib.rs`).
7. For the next builder in Ledger and bounds proofs:
   - Fact: Ledger and bounds proofs | measure with `nikaia lower-std --bounds --asserts > R` for the compiler package (5m33s user) and `nikaia check --bounds packages/logic/src/sv_sat.nika` for logic (75 s user without a proof file); 2026-12-06, bc518154d.
   - Fact: Ledger and bounds proofs | rows on 2026-12-06 at bc518154d: compiler counter 322, length 91, proved 5507; logic counter 102, length 82, proved 1161 (at 60131353e: 325/91/5501 and 123/82/1125).
   - Fact: Ledger and bounds proofs | the largest groups left: two parameters as long as each other (8 of 22 sampled length rows, `derived_claims` in `bounds_derived.nika`) and lists pushed together in an inner `for` (`loop_block` in `prover_loops.nika`); 2026-12-06, bc518154d.
