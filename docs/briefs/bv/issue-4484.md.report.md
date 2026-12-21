Result: done
Files: packages/logic/src/sv_bv.nika packages/logic/tests/a_bv_constant_multiplier_costs_its_rows.nika packages/logic/tests/a_bv_constant_multiplier_costs_its_rows.stdout packages/logic/tests/a_bv_extended_division_costs_its_gates.nika packages/logic/tests/a_bv_extended_division_costs_its_gates.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived
Commit: solver: a bit-vector multiplier or divider is charged the rows it builds (ADR-solver-bv-v1 D3, D7)
Body: `bv_operation` charged `3·w²·(n−1)` per `bvmul` and `12w²+13w` per division before building. Now `bv_multiplier_cost` charges per row of the second operand: none for a constant false bit, `2w` (the adder) for a true one, `2w + (w−i)` otherwise. `bvmul` takes as its row operand whichever operand has fewer live bits (`bv_live`), so `(bvmul (_ bv2 32) x)` costs 64, not 3 072. `bv_divide_gates` charges the fixed `sv_bv_divide_cost(w)` (now without the multiplier) plus the rows of the divisor at width `2w`. Its upper `w` bits are false and are not charged, and neither are the constant bits of a zero-extended divisor. For a signed division whose divisor sign is not the constant false, the magnitude counts as all unknown. The guard `w > limit / w` stays, so a 1 000-bit multiplier or divider is still refused before it is built. Steps 1 and 2 are one commit because both change the same charge in `bv_operation`.
Fixes: #4484
Pushed: local 23707ebadd5b2ea94768e779cd90ec6a39397656
Tests: the new tests a_bv_constant_multiplier_costs_its_rows and a_bv_extended_division_costs_its_gates pass with their .stdout; on HEAD's sv_bv.nika (a package copy) both failed: `400 doublings against sums: unknown (overflow) 0` and `six extended divisions: unknown (overflow) 0`. `compare --timeout 60` on jain_1 .21, jain_2 .17 and predicate_150: all three `ours unsat` (382 ms, 545 ms, 3 043 ms), wrong 0, overflow 0 (z3 and cvc5 are not on the path here, so only ours ran, checked against the files' status). The other `a_bv_` tests of packages/logic were run too : 17 passed, 0 failed; pre-push green (fmt, derived, area-tests solver_ prover_, warnings none above the census).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The solver's bit-vector reader charges a multiplier or divider for the rows it builds, so a multiplication by a constant and a division of zero-extended values no longer stop at the gate bound of ADR-solver-bv-v1 D7 (three SMT-LIB QF_BV files now answered).
Issue: complete
Owner: none
Comment: none
Friction: the first test version, with six divisions of free 64-bit values, took 19 s in the rod and ran past the 300 s test timeout; a chain of 399 full 32-bit multipliers was OOM-killed. Both were replaced with cheaper shapes, which cost two 6-minute test runs.
Disk freed: target/b4484 scratch removed; target/nikaia-project-tests 872M, disk 41G free, no new cache entry over 100 MB
Reviewed: 99c527695522232193d4c7adc6a7efe482121f640723ae8bed20bae831510058
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhegiAdeTrG2dL94YxY
