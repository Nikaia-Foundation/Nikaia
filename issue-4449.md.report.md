Result: partial
Files: packages/logic/src/sv_poly.nika packages/logic/src/sv_alg.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_check.nika packages/logic/src/sv_ask.nika packages/logic/src/sv_trim.nika packages/logic/tests/a_polynomial_step_is_replayed_exactly.nika packages/logic/tests/a_polynomial_step_is_replayed_exactly.stdout packages/logic/tests/a_multiplier_is_proved_as_polynomials.nika packages/logic/tests/a_multiplier_is_proved_as_polynomials.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/nikaia.proofs.d/40efbaa9a30e4e9df8c99e34f34c4d6ec6428c205cb5aeeed672abc8d5f83ed3 packages/logic/nikaia.proofs.d/4bb5246c06c1c6e16dc380a621a6e5a0e384903f22e65f67630b24448eb8fccf packages/logic/nikaia.proofs.d/6403ebdbaad3972e5a3750e5abf18d7c0090bb2e90ecb50b60a5225ba26801c1 packages/logic/nikaia.proofs.d/a87cf3f4b86aefd89dffcaad449abf4c218a0bcd37525c4e7ea469fc29150085 packages/logic/nikaia.proofs.d/33aea64aa4d96f4a9e765b491b1802cce4c3fca6565fa3170c22c7958fc34ecb packages/logic/nikaia.proofs.d/9241d5d7d00c96ec5c34a116cdc5a3ea814e19b45736651f029f51e350ad78b7 packages/logic/nikaia.proofs.d/a0538abfa85212a67276539129043dbb1b13b67bcea440f567c50b52fdb4cff4 packages/logic/nikaia.proofs.d/dada40bc6a69f940ede75f2807dbf5f626a7cd36ece90d5ab974ddbf0494eb7a docs/solver-research.md
Commit: logic: multipliers proved as polynomials, by polynomial proof steps sv_check replays exactly
Body: Six proof steps (ADR-solver-proof-rules-v1 D4: PolyClause, PolySum, PolyMul, PolyMod, PolyExtend, PolyLemma; text letters p a m q e L) over the 0/1 ring, checked in BigInt by sv_check (sv_poly.nika holds the polynomials). sv_alg.nika reads AND/XOR/OR gates from their Tseitin clauses as polynomials, reduces a miter's spec backward (AMulet order, bucketed by highest atom), logs the reduction as these steps, and on a nonzero remainder gives a counterexample kept only when every clause holds. 64-bit array miter a*b vs b*a proved and checked in about 15 s; figures in solver-research 7.5.
Part: #4449
Tests: logic package nikaia test 132 passed 0 failed; a_polynomial_step_is_replayed_exactly (12 cases) and a_multiplier_is_proved_as_polynomials (2/4/8-bit proved with accepted proof, wrong gate refuted with holding model) pass
Gate: green
Deviation: the 64-bit array miter is a*b against b*a, not against a spec word; Booth multiplier, routing in the strategy layer and the QF_BV measurement not built (no bit-blaster on this lane)
Found: NK1343 internal compiler error (rustc mismatched types) when a for-loop binding is moved into an enum variant: `enum E { A(Vec[i64]), } fn main() throws { let used: Vec[Vec[i64]] = [[2]]; let mut out: Vec[E] = []; for q in used { out.push(E::A(q)) }; println(f"{out.len()}") }` gives error[NK1343] Rustc output: mismatched types on pin and HEAD fast build, should print 1 (it does with E::A(q.clone()), and v.push(q) into a Vec works); also fails with `for (i, q) in used`; cause unknown, suspected the lowering of a variant constructor from a lent loop binding
Needs: #4249
Changelog: Multipliers proved as polynomials: an algebraic engine (sv_alg) proves array multiplier miters by gate polynomials, with polynomial proof steps sv_check replays exactly
Issue: meets I1-I13; Done when needs the bit-blaster of #4249 for routing and the QF_BV files, which this lane lacks
Comment: #4449 Built: polynomial steps (sv_poly, sv_proof, sv_check), engine sv_alg (array multiplier miters, 64-bit proved+checked ~15 s; CDCL needs 3 min 27 s on 8-bit), tests. Left: Booth multiplier, routing before bit-blasting and QF_BV measurement, which need the BV layer of #4249 on the lane.
Friction: a for-loop binding moved into an enum variant constructor draws NK1343 (`out.push(E::A(q))`), an explicit clone was needed
Reviewed: 05d0f8df6e04d9dc20db717e0d767141d6e7fde1dcbdb5039bf89b75d580aeb3
Pushed: local a733d42d3e849f1439db82bbbac49ef375dc3d7b
Owner: none
Disk freed: none; target/nikaia-project-tests 981M, / 27G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
