1. **Most turns:** checking the I7 claim. It needed a profile and the callers of `pb_clause` before I could see that reasons were already lazy. After that, an experiment with unwatched reasons, which I reverted. Then two set runs used the wrong engine string, and the colouring constants were not encoded as I expected.
2. **Looked up:** how the rod engine string takes params (`new:cases=1099511627776,pb=...`); the atom normal form `row <= 0` (ADR-270 D19); how `sv_strategy_pick` and `SvBoundedFeatures` work; and the set layout under `target/pbset/snap`.
3. **Checks:** callgrind on l030 at HEAD and after the fix, both useful. The PB set ran four times; the run without `cases=` was wasted. Also the QF_LIA set on both binaries, the package tests, and pre-push. Wasted: one rod build for a debug `eprintln`, which the package refuses with NK2605.
4. **One change:** the brief should give the exact rod command and the set-runner line (engine `new:cases=1099511627776`, binary path from `solver.nika build`). A bare `new` stops at 1024 cases, and `unknown (cases)` looks like a regression.
5. **What the issue lacked:**
   - `wrong I7`: it says reasons are written at propagation time. In fact `pb_imply` already stores `sv_pb_reason()-k`, and 528,861 of 529,271 `pb_clause` calls come from `learn_conflict`, through cut-mode fallbacks.
   - `broke I5`: it did not give the `pb=clauses` comparison (l030 1.2 s against 5.7 s), which a single run settles.
   - `knowledge: Core | the rod's engine argument needs cases=1099511627776, or a file stops at 1024 cases.`
6. **Traps for the next builder:**
   - Fact: Core | Package code cannot `eprintln` for debugging (NK2605); show the value through a stats line or an `sv_features_shown` field instead.
   - Fact: Solver | Over the integers an atom is `row <= 0`, so `x+y+z >= 1` is stored as the negation of `x+y+z <= 0` (constant 0, not -1).
   - Fact: Solver | A rod build (`solver.nika build`) rewrites `packages/logic/nikaia.{contracts,derived,lock,proofs}`; commit them with the change.
7. **For the next builder in this area:**
   - Fact: Solver PB | Measure with `valgrind --tool=callgrind $(nikaia run scripts/solver.nika -- build | tail -1) new:cases=1099511627776 target/pbset/snap/3COL/normalized-3col-almost3reg-l030-r029-n1.smt2`.
   - Fact: Solver PB | 2026-12-20, 527adfc9: l030 at 9.06 G Ir (from 32.22 G at d5425cecf); `propagate_clauses` now 33 %, `pb_propagate` 13 %, `pb_imply` 7 %.
   - Fact: Solver PB | 2026-12-20, 527adfc9: PB set at 10 s solves 72/77 (colouring 16/19, SUMINEQ 11/13, subsetcard 31/31); QF_LIA solves 578/655; no wrong answers.
   - Fact: Solver PB | 2026-12-20, d5425cecf: `pb=clauses` everywhere loses SUMINEQ and subsetcard-geq files, so the pick is per family (`SvBoundedFeatures.unit`).
