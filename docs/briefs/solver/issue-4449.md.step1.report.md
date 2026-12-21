Result: partial
Files: packages/logic/src/sv_poly.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_check.nika packages/logic/src/sv_ask.nika packages/logic/src/sv_trim.nika packages/logic/tests/a_polynomial_step_is_replayed_exactly.nika packages/logic/tests/a_polynomial_step_is_replayed_exactly.stdout
Commit: logic: polynomial proof steps over the 0/1 ring, replayed exactly in BigInt by sv_check
Body: Six steps (ADR-solver-proof-rules-v1 D4): PolyClause reads a clause as the product of its literals' negations; PolySum adds entries with BigInt multipliers, modulo the GCD of their moduli; PolyMul multiplies by a polynomial; PolyMod weakens the modulus to a divisor; PolyExtend names a fresh 0/1 atom; PolyLemma turns a polynomial into the clause whose falsifying assignment leaves a constant the modulus and the open coefficients' GCD do not divide. sv_poly.nika holds the polynomials (sorted monomials, BigInt coefficients, x^2 = x). Text letters p a m q e L; a log with polynomial steps is kept whole by sv_trim.
Part: #4449
Tests: a_polynomial_step_is_replayed_exactly (12 cases: valid refutation, wrong product rejected, modulus and extension checks) passes
Gate: green
Deviation: none
Changelog: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
