1. **Most time:** the three build cycles. A `bounds_*.nika` change makes `lower-std` re-prove std, so each cycle ran for many minutes. The second cycle was needed because the first fix covered only the bounds walk. Running the probe after the first build showed NK1207 was still drawn at calls, and the cause was in the prover.
2. **Looked up:** which walk records an index's check for the callers. That is `prover_calls_in` / `prover_blocks_in`, not `prover_match`. I also looked up how `--known --filter` and `.bounds` blessing work (an empty `.bounds` plus `--bless` writes it). The brief could have named the prover files next to the bounds walk.
3. **Checks run:**
   - old-binary probe (fails before)
   - two cycles plus a fixpoint build
   - `--known --filter`, `--bless`
   - clippy, `pre-push` with expectations (843 tests)
   - the item-2 probes

   None were wasted. The item-2 probes only served the report.
4. **One change:** for a "not proved / refused" bounds issue, the brief should say to run both `check --bounds` and `run` on the probe with a bad argument. Then a gap in the prover's own walk shows before the first build.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, `crates/nikaia/src/bounds`, does not exist. The fault was in `bounds_walk.nika` `bounding_expr` and in `prover_walk.nika` `prover_calls_in`/`prover_blocks_in`.
   - `broke I8`: the Done when covers one shape, but the decision added three more items for #1628's other sites.
   - `broke I5`: the probe showed only the `--bounds` line, not the NK1207 a bad argument draws.
6. **Traps:**
   - Fact: Ledger and bounds proofs | A bounds fix must also reach the prover's `prover_calls_in`/`prover_blocks_in` (prover_walk.nika). They walk the arms of a `let`/`return` value outside `prover_match`, so `--bounds` can say proved while a call still draws NK1207.
   - Fact: Core | A new `.bounds` expectation is written by creating an empty `NAME.bounds` and running `nikaia test --filter NAME --bless` in `tests/compiler`.
7. **For the next builder here:**
   - Fact: Ledger and bounds proofs | A guard's facts enter `bounding_expr` in bounds_walk.nika (`bounding_assume`/`bounding_assume_not`) and `on_the_path` plus `scope.facts` in prover_walk.nika. A call carries a check as `path → claim` (`precondition_at`, prover_scope.nika).
   - Fact: Ledger and bounds proofs | On 2026-12-13 at commit 698a6976, the fix proved 5 more std index sites: `project_tests_first_difference` ×2 and comptime_tree.nika ×3.
