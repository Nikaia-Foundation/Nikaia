1. **Most time:** the callgrind count of `packages/logic` for item 5. It ran about two hours, was killed at 7000 s, and gave no figure. After that came three re-proving `lower-std` cycles of about 10 minutes each. Finding the cause in sv_sat took about 15 probe turns, because `--bounds-trace` shows no goal for a derived claim.
2. **Looked up:** where derived claims are asked compared with where the call's arguments are walked (bounds_walk 13250). The guard → claim pipeline (`derived_guards_at`, `element_index`). That ADR-prover-array-terms-v1 D2 says nothing about `push`. That a whole-number cast keeps its value or stops (Part III A.2). The brief could have named `bounding_derived_call`'s order and sv_sat's `u32` heap.
3. **Checks run:** reduced probes on the old and new binaries (decisive). `check --asserts` on sv_sat (it named the method that drops the rule). Native digests of the `check.*` rows. A callgrind count of `scripts/gate.nika`. Wasted: the first build cycle, built on a wrong reading of `rules_element_read` without checking the walk's order first, and the callgrind run on `packages/logic`.
4. **One change:** builder.md should say that a counted gate on `packages/logic` cannot be done under callgrind in a run. Name the agreed way instead (a smaller package file, or a figure from the driver).
5. **What the issue lacked:**
   - `broke I7`: the last comment named only the inline argument as the cause at 960. The `u32` casts and the builder loop's push were unchecked causes.
   - `broke I5`: item 5 does not say how to count a run over an hour under callgrind.
   - `knowledge: Prover | derived claims at a call are asked before the call's arguments are walked, so facts stated at an argument's read (pair instances) must be handed to the claim directly.`
6. Trap lines for the next builder:
   - `Fact: Prover | --bounds-trace LINE prints "no goal" for a call's derived claims; compare the callee's derived row with a guarded twin of the call to tell an unproposed claim from an unproved one.`
   - `Fact: Prover | the walk does not take xs.push(e) as a write of e at the old length (not decided, D2 names only xs[i] = e), so a read of the pushed element right after the push knows nothing.`
7. For the next builder in this area:
   - `Fact: Measuring | callgrind of check --bounds packages/logic/src/sv_sat.nika passes 7000 s (natively about 120 s), 2026-12-07 at 3b6830a7c; count scripts/gate.nika instead: 848,305,504 Ir at 3b6830a7c, 848,391,461 at dce16e7be.`
   - `Fact: Prover | sv_sat 960 now waits only for push-as-write at sv_sat.nika 204 (sv_sat_book's loop); with that call guarded, a reduced copy of sv_sat's heap proves heap[start] (2026-12-07, dce16e7be).`
