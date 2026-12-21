1. **What cost the most:** two package test runs of about 6 minutes each, mostly building. The first was wasted because `tail -30` cut off the failure lines. The second showed that my first test shapes were too heavy: a 399-deep chain of full multipliers died in the OOM kill, and six divisions of free 64-bit values ran past the 300 s test timeout.
2. **What I looked up:** where the solver rod binary lives (`target/solver-rod/*/solver_rod`), that `solver.nika run` refuses files outside the repository, that z3 and cvc5 are not installed, and that the arena keeps no duplicate table (`push` per gate). The issue gave the `bv_operation` path and the ADR, and that was enough for the code.
3. **Checks:** run directly, the rod answered each candidate `.smt2` in 1 to 19 s, which was the right speed for trying shapes. The fails-before run on a package copy with HEAD's `sv_bv.nika` was useful, as were the 17 `a_bv_` tests, `compare` and pre-push. Wasted: the first test run, which I filtered with `tail`, and writing the tests before timing their shapes in the rod.
4. **One change:** builder.md should say that a test of `packages/logic` is a slow `nikaia test` (about 6 minutes cold), so its shapes are timed first as `.smt2` files with the rod binary under `target/`.
5. **What the issue lacked:**
   - `knowledge: Prover | packages/logic tests build the package from the working tree, so $NIKAIA_OLD runs your change and a fails-before needs a package copy holding HEAD's file.`
   - `rules-gap: the issue asked for a test of a division of two free 64-bit values "read and answered", without saying that answering it takes about a second and six of them about 19 s.`
   - Otherwise the issue was complete: probe, table, ruled-out path and limits.
6. **Traps for the next builder:**
   - `Fact: Prover | solver.nika run/compare refuses a path outside the repository ("is not below the directory it runs in"), so copy probe .smt2 files under target/ first.`
   - `Fact: Prover | The rod binary is target/solver-rod/<hash>/solver_rod, run as "solver_rod new:cases=1099511627776 FILE", about 1 s per small QF_BV file with no package rebuild.`
   - `Fact: Core | Never filter nikaia test output with tail: the failure diffs sit above the warnings, so send it to a file and grep "^program|^---|^[-+] ".`
7. **For the next builder in this area:**
   - `Fact: Solver QF_BV | The gate charges live in bv_operation in packages/logic/src/sv_bv.nika (bv_multiplier_cost, bv_divide_gates, bv_live); the bound is sv_bv_gate_limit() = 1 000 000.`
   - `Fact: Solver QF_BV | compare --timeout 60 on jain_1 .21, jain_2 .17 and predicate_150: ours unsat in 382 ms, 545 ms and 3 043 ms, peak 1 356 MiB, wrong 0 (2026-12-21, commit 23707eba; z3 and cvc5 not on the path).`
   - `Fact: Solver QF_BV | A bvudiv of two 64-bit values zero-extended to 128 bits is answered sat in about 1.1 s by the rod, and six of them in 19 s (2026-12-21, 23707eba).`
