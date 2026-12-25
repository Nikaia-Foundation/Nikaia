1. **Most time:** the first `check --bounds` on `packages/logic` took 55 s, and I ran it twice (once to see it, once to save the trace). After that it was mostly reading sources: `assign`'s callers in two files, and ADR-prover-found-facts-v1 D4, D8, D11 and D15.
2. **Looked up:** the text of D8 and D11, to judge whether "result < 2·len" is a defect or a new form. I also had to find where the callee result relation is built (`BoundsReturns.within`/`under` and `bounding_return_relations` in `bounds_walk.nika`), and that `decide`, `add_lemma` and `assign_unit` are also called from `sv_smt.nika`. The brief could have named all of these.
3. **Checks:** the sv_sat trace, plus six reduced probes (a–f). Probes a and f were wasted: their `return 0` / `?? 0` fallback cannot hold on an empty list, so they fail for a reason that has nothing to do with the issue.
4. **Biggest saver:** in a D11 issue, list every call site of the target function across the whole package, not only its own file. That would have shown at once that `assign` depends on theory literals from another file.
5. **What the issue lacked:**
   - `wrong I7`: it says "none over value", but the rule `length activity value` is already found.
   - `broke I7`: it names no cause for the open goal. The real cause is that no claim on `l` holds at every caller.
   - `rules-gap`: no rule asks an issue about a derived precondition to list the callers outside the function's own file.
   - `knowledge: Prover | D8's found result relation takes only coefficient 1 against a length (`within`/`under`), so `return v << 1` gives no `result < 2*len`.`
6. Traps the next builder will meet:
   - `Fact: Prover | A probe of a callee's result bound must leave by `?? return` or `null`, never a `return 0` fallback, since 0 < len fails on an empty list and hides the shape under test.`
   - `Fact: Prover | `check --bounds --bounds-trace F:L` on a file of `packages/logic` checks the whole package (about 55 s); save it to a file once and grep it.`
7. What the next builder in this area needs first:
   - `Fact: Ledger and bounds proofs | sv_sat.nika: 159 indexes, 91 proved; 132 operations, 82 proved (check --bounds, 2026-12-06, a25a2355a); `assign` (lines 345-369) waits on one derived claim, `l < 2*value.len()`.`
   - `Fact: Ledger and bounds proofs | The literals `assign` receives come from arena literal slots, `pick`'s `v << 1` and sv_smt's theory literals; each needs a new rule form (supervisor decision, #3239).`
