1. **Most time:** waiting on builds. The first cycle took 5 minutes, then a fixpoint cycle with a measurement, then the test run over the 101 derived tests and the ledger refresh. Each step was needed, but together they ran about 25 minutes.
2. **Looked up:** where the driver's figure comes from (`drive_proved`: `lower-std --bounds --asserts` plus `scripts/proved.nika`, which takes only a path below the checkout). How D11's widened shapes are proposed (`derived_widened`, and whether a constant end is allowed in ADR-prover-found-facts-v1 D11). `length_below()` = 2^60.
3. **Checks:** a HEAD baseline measurement (decisive), a small `check --bounds` probe (decisive), the fails-before run on `$NIKAIA_OLD`, the cycle, the fixpoint, the 101 derived `.bounds` tests, ledgers check and refresh, pre-push. Nothing was wasted; the first `proved.nika` call failed on a scratchpad path.
4. **Brief change:** for a "figure fell" issue, measure HEAD first and say how (the command and that `proved.nika` needs a path inside the repository). The target may already hold, as it did here.
5. **Issue judgement:**
   - `broke I5`: the figure was not re-measured at HEAD; HEAD already held 65.59 % when the run started.
   - `rules-gap`: no binaries of the range's endpoints are kept, so To build 1 (a per-function diff) costs two cold builds; no rule tells an issue to say whether that is affordable.
   - `knowledge: Prover | a derived claim may have a constant end (DerivedClaim.fixed); length_below() is 2^60 and is what a caller's for-binding over a length proves`.
6. Traps:
   - `Fact: Prover | a change to derived claims re-blesses every .bounds whose "derived" line gains a claim (7 of 101 here) and makes benches/lowering, examples/json, packages/logic and packages/yaml nikaia.proofs stale; run ledgers.nika -- --refresh before committing.`
   - `Fact: Scripts | scripts/proved.nika refuses a report outside the checkout ("not a relative path below the working directory"); write it under target/.`
   - `Fact: Core | bounds_derived.nika was not in fmt's style at 4ebb9a136, so check for unformatted files before editing.`
7. Area facts:
   - `Fact: Ledger and bounds proofs | measure: target/fast/nikaia lower-std --bounds --asserts > target/R; nikaia run scripts/proved.nika -- target/R (2.5 min warm).`
   - `Fact: Ledger and bounds proofs | 2026-12-06 at 4ebb9a136: operations 1811/2761 (65.59 %), indexes 3740/4728; at 066be25b: operations 1825/2761 (66.10 %), D11-callers group 269.`
   - `Fact: Ledger and bounds proofs | D11 widened proposals: derived_widened in bounds_derived.nika, capped by most_widened() = 8 after most_claims.`
