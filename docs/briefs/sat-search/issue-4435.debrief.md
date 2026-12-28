**State:** steps 1 (01dfa403) and 2 (14116830) are committed locally. Step 3 is uncommitted in `packages/logic` (`src/sv_gates.nika`, edits to `sv_inproc`/`sv_dimacs`/`sv_rod_line`, the new test with a placeholder `.stdout`), and its gate code has not yet eliminated a variable in any run. Step 4 and the final report are not done.
1. **Cost:** two whole-package runs (about 8-10 min each) and reading moved counters; about 8 turns narrowing an NK1343; three tries at a multiplier file that reaches a round.
2. **Looked up:** kissat's elimination limits and gate order, `sv_xor_gather`'s contract, `c_spelled`, closure/range/`Pos` syntax.
3. **Checks:** step 2: whole package (194 passed, 9 failed on moved output, then blessed and passing), `solver_regress` and pre-push green. In the random test, 40 queries gave 20 sat, 20 unsat, 179 eliminations, all checked. Wasted: a seed scan ending in `assert(false)` (refused at compile time) and multipliers with near-maximal products (about 10 conflicts).
4. **Best change:** have the brief say that rounds run only at a restart after 500 conflicts, and name a test file that gets there.
5. **Issue lacked:**
   - `broke I5`: pigeonhole 6-into-5 stays under 500 conflicts, so it never eliminates; no sized multiplier is given.
   - `wrong I4`: the line numbers of `sv_xor_gather`, `xor_extend` and `solve` were stale (rule number from memory, not checked).
   - `rules-gap`: it does not say that existing tests' counters will move, or which ones.
6. `Fact: Lowering | An untyped literal loop variable indexing a Vec is NK1343 "type annotations needed" when it is not known non-negative: "for s in 0..<2 { n += rest[s].len() }" then "let s = k", or "for s in -1..<2" with a guard (pin f0fa18f5, 2026-12-24); not yet filed.`
   `Fact: Core | "nikaia fmt" re-indents unrelated blocks in sv_sat.nika and sv_rod_line.nika; undo those hunks.`
7. `Fact: SAT search | Key files are sv_inproc.nika, sv_gates.nika (uncommitted) and sv_xor.nika; "xor:rows=0,elim=0|1" compares without and with elimination, elim=2 (gates) is uncommitted.`
   `Fact: SAT search | A 10-bit multiplier CNF for prime 300007 is refuted in 667 conflicts with 0 restarts, so no round runs; use a larger one (2026-12-24, step 3 tree on 14116830).`
   `Fact: SAT search | Definition chains 170/610 seed 2: sat, 683 variables eliminated, 3615 clauses removed, 1900 resolvents (2026-12-24, 14116830).`
   `Fact: SAT search | Step 4's measure is "nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --files target/satcomp", about 40 min; not run for steps 1-3.`
