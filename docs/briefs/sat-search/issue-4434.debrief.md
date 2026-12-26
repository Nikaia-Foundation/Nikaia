1. **Most time:** the two compare runs, about 45 minutes each in the background. Next came the four `a_bv_*` failures: they looked like a regression of my change until a HEAD copy showed they were already red (one extra 40 s build). The first HEAD compare also died at once on a symlinked `target/satcomp`.
2. **Looked up:**
   - The stats line lives in `sv_dimacs.nika`, not `sv_sat.nika`.
   - `sv_smt.nika` drives `pick`/`backjump` with its own restart loop, so focused mode had to stay the default.
   - pre-push `derived` wants the package ledgers committed.
   - How `compare --sat` behaves without kissat (it runs ours only).
3. **Checks:**
   - Useful: package tests by filter, one full package run, `warnings.nika`, pre-push, both compares.
   - Wasted: a first package test run whose `out is` lines came out cut off; a first pre-push before the ledgers were rebuilt; the symlinked compare.
4. **One change:** say in the brief that a `packages/logic` change commits `nikaia.derived/.contracts/.lock/.proofs` after `nikaia build`, and list the tests already red on `develop`.
5. **Issue judged:**
   - `wrong I3`: it forbids touching `sv_dimacs`, but the stats line its tests read is printed there.
   - `rules-gap`: step 4 needs kissat and CaDiCaL installed and does not say so.
   - `knowledge: Measuring | to credit a change on the SAT sample, run compare on a git archive of HEAD too, since 731a2548's 11 had already become 14`.
6. **Traps:**
   - Fact: Core | a `packages/<pkg>` source change makes pre-push `derived` red until the ledgers written by `nikaia build` in that package are committed with it.
   - Fact: Measuring | `solver.nika compare --files` refuses a symlinked directory ("leaves the root"), so give a scratch copy `cp -al target/satcomp`.
   - Fact: Probes | the `a_bv_*` programs of `packages/logic` were red on develop at 47e13fdfc (`refuted 1/walk` printed as `refuted 3`), so do not re-record them as yours.
7. **For the next builder in this area:**
   - Fact: SAT search | the modes live in `sv_sat.nika` (`solve`, `search`, `mode_due`, `switch_mode`, `rephase`, `keep_phases`, `average_glue`), and the stats line in `sv_dimacs_line_limited`.
   - Fact: SAT search | to measure, run `nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --files target/satcomp` after `fetch-sat` (613 MB, about 45 min with ours only).
   - Fact: SAT search | 2026-12-21, ours only: 47e13fdfc solved 14/128 (PAR-2 108.8 s), eacf3a6f9 solved 25/128 (PAR-2 100.5 s), 0 wrong in both.
