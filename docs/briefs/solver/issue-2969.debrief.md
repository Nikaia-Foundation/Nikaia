1. **Most time:** waiting on the cycle. Changing `bounds_walk.nika` makes `lower-std` re-prove std, so the cycle took about 25 minutes, and each `lower-std --bounds --asserts` run took about 4 minutes. The thinking itself was short: three probe variants found the cause in about 5 turns.
2. **Looked up:** where D10 is built (`bounding_struct_wholes`, `bounding_field_built`, `bounding_fields_found`, the hook in `bounding_let`) and the D10 text in the ADR. Also that `proved.nika` refuses a report outside the working tree. The brief could have named D10 as the place to extend.
3. **Checks run:** probes with `check --bounds`; the cycle plus a fixpoint build; the new test with `--both-settings`; the `a_struct_result*` tests; `ledgers.nika --check`; clippy; fmt; pre-push. Nothing was wasted. Clippy probably was not needed, since only lowered Rust changed.
4. **One change:** an issue that sets a figure as its goal should say to re-measure at HEAD first. The figure had already recovered here, so the goal had to be taken from the sites rather than from the percentage.
5. **What the issue lacked:**
   - `broke I5`: the Done-when figure was already met at HEAD before the run, so it measured nothing about this issue.
   - `broke I7`: the cause was not marked. The real cause was a missing fact for tuple-result parts (D10 covered struct fields only), not a guard the prover "cannot see".
   - `rules-gap`: step 1 names commits whose binaries no run keeps, so the diff could not be run without a cold build.
6. **Traps:**
   - Fact: Core | `scripts/proved.nika` refuses a report path outside the checkout, so write `lower-std --bounds --asserts` output under `target/` and not the scratchpad.
   - Fact: Prover | Before you trust a `--bounds` site diff between two binaries, remove the line numbers: an edited `bounds_*.nika` shifts every site and every "loop on line N" reason.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | D10 found facts per result field live in `bounding_struct_wholes`, `bounding_field_built`, `bounding_part_found` and `bounding_field_found` (`bounds_walk.nika`); a tuple part is the field `"k"`, and a destructured tuple is #3284's, no decision yet.
   - Fact: Ledger and bounds proofs | `lower-std --bounds --asserts` at c974f3597 (2026-12-06): indexes 3737/4728 (79.04 %), operations 1805/2761; with commit 0191b6a1: 3740/4728 (79.10 %), 1811/2761, 2266 left at run time.
