1. **Most time:** working out which form of the fact would actually bound `(buffer.len() - size) * 1000`. Reading `bm_ensured` and the http1 contracts took about 6 turns before the length probe showed that no `self` form can prove it.
2. **Looked up:** ADR-prover-walk-v1 D11 (a length is only below 2^60), the `http1::Buffer`/`Head` contracts in `std.contracts`, and `bm_ensured`/`bm_each` in `bounds_matched.nika`. The brief could have named D11 and pointed at the contracts.
3. **Checks run:** `check --bounds` on examples/http, plus three scratch probes (lengths times 1000, the decided fact as `assert`s, the guard with a `body_cap` cap). None were wasted. Reading `bm_collected`/`bm_required` was more than I needed.
4. **One change:** a decision that names a fact which "proves" a site should come with the probe that shows it, the fact written as an `assert` and the site printing `proved` (I8a). The supervisor should run it before setting `ready`.
5. **What the issue lacked:**
   - `wrong I8a`: the comment says `ensures` naming `self` proves :430, but D11 bounds lengths only below 2^60, so the product stays outside ±2^62.
   - `broke I5`: the decision has no probe showing :430 proved under the proposed fact.
   - `knowledge: Ledger and bounds proofs | a length times a constant above 4 is never proved from D11 alone; it needs a tighter bound from the program.`
6. Fact: Core | Before building a ledger form a decision says "proves" a site, write the fact as an `assert` in a scratch probe and run `check --bounds`: if the site stays checked, the run is blocked on the decision.
7. Facts for the next builder in this area (topic section: Ledger and bounds proofs):
   - Fact: Ledger and bounds proofs | `bm_ensured` in `crates/nikaia-std/src/compiler/bounds_matched.nika` reads `ensures` over the parameters and `result` only; `bm_each` already accepts `self.len()`.
   - Fact: Ledger and bounds proofs | measure with `cd examples/http && nikaia check --bounds src/main.nika`. On 2026-12-12 at 5f479a33b: 6 operations, 1 proved; :412 and :430's `* 1000` checked, :430's `buffer.len() - size` proved.
   - Fact: Ledger and bounds proofs | 2026-12-12 at 5f479a33b: `assert(cap <= 2^40)` plus the guard `v.len() < s + length` with `length <= cap` proves `(v.len() - s) * 1000`.
