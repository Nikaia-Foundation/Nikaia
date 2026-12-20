1. **Most turns:** finding a pivot rule that is faster on the cut_lemma files without losing other files. The QF_LIA set runs took about 5–10 minutes each, and I ran four of them (base, bland_after=0, bland_after=8, the entered-left trigger) before the lattice-gated version. Rebuilding the rod to change one temporary trace took another five builds.
2. **Looked up:**
   - The rod's command line: `new:cases=1099511627776`, and settings as `name=value`.
   - That `run` takes no `--files` flag.
   - That the work figure counts `1+2·pivots`.
   - That `sv_params()` carries a version string, pinned by a test at sv_strategy.nika:1873.
   - Where the pick decides on the lattice (`sv_strategy_pick`).
   - That the generated `nikaia.contracts/derived/lock/proofs` files are committed together with logic commits.
3. **Checks run:**
   - Callgrind on the base and on Bland from the start.
   - Pivot and split traces per stage.
   - Four QF_LIA set runs.
   - `compare`.
   - The package tests twice.
   - The new test against the unfixed code.

   **Wasted:** the basis-hash cycle trigger (true cycles are rare), the plain `bland_after` set runs, and the second whole-package run, which only re-confirmed two expectation updates.
4. **One change:** a trace switch in the rod (per-check pivots, splits per stage) would have saved about five rebuilds. Next best: the brief could list the rod's direct command line and say that `nikaia.*` generated files go into the commit.
5. **What the issue lacked:**
   - `wrong I7: 187592–295536 are work (1+2·pivots), not cases; there are ~1130 cases and ~60 pivots per case`
   - `wrong I7: both fixes the decision offers (warm start; i64 pivots with a big fallback) already exist in sv_simplex`
   - `knowledge: Solver | changing the entering rule for every query loses c_inference files; gate it on the query's features`
6. Traps:
   - `Fact: Core | a trace eprintln in a logic function adds "locks = true" to nikaia.contracts; remove the trace and re-test before committing`
   - `Fact: Solver | changing a default of sv_params bumps "sv-params-N" in sv_strategy.nika and its test expectation`
7. Measured in this run:
   - `Fact: Solver | the rod runs directly as target/solver-rod/<hash>/solver_rod [--stats] new:cases=1099511627776[,setting=v] FILE; nikaia run scripts/solver.nika -- build prints the path`
   - `Fact: Solver | five slowest seeds files: pivot share 62.0 %→49.3 %, total 33.0 G→13.2 G Ir (callgrind, 2026-12-20, e9ec4b04c→cae95ee5)`
   - `Fact: Solver | cut_lemma_01_002: compare ours 435 ms, z3 143 ms; the earlier stages hold 44 % of the pivots; one pivot costs ~40k Ir (2026-12-20, cae95ee5)`
   - `Fact: Solver | QF_LIA 581 files at 10 s: 576 solved, 0 wrong, 3 timeouts (2026-12-20, cae95ee5)`
