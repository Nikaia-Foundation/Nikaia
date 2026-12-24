1. **Cost:** waiting, not turns. The whole sample took 40 min, the 14-file bound trial about as long, and the package tests plus pre-push about 40 min on a machine at load 8 to 19.
2. **Looked up:** Nikaia forms my first draft got wrong (`Vec::filled`, `ref mut` parameters, `.to_vec()`, `byte_at`), and where `walk=N` has to be passed through (`sv_dimacs.nika`, `sv_rod_line.nika`).
3. **Checks:** walk filter, whole package (214 passed), `rephas` filter, pre-push twice, one whole sample, paired runs. Wasted: one walk-filter run over 10 min, because my program test used a 300-variable formula needing 1,033,643 conflicts. The `rephas` rerun was only for one fmt line I should have wrapped before the package run.
4. **One change:** the brief should order a paired queue (setting off and on, same files, same load) before the whole sample. The recorded baseline came from another load, so 18 against 23 could not be read alone.
5. **Issue lacked:**
   - `rules-gap`: no rule asks a measuring issue to require a same-load control run; the baseline here was only a recorded total.
   - `rules-gap`: "every bound tried" named no bounds and no smaller sample that suffices; I ran 500 and 5000 on 17 files only, and those mostly favour no walk.
6. **Traps:**
   - Fact: Core | Run a new random-formula test program's input through the built solver first and read its conflicts, since a hard one can hold `nikaia test --filter` past 10 minutes.
   - Fact: Core | Format a scratch copy of the changed `.nika` files before the whole-package run, since a later re-wrap changes the ledgers and needs another test run.
7. **SAT search:**
   - Fact: SAT search | The rephasing cycle is `rephase` in `packages/logic/src/sv_sat.nika`, the walk is `sv_probsat.nika`, and `xor:walk=N` sets its effort (default 0).
   - Fact: SAT search | Measure with `nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --settings walk=50 --record target/research/NAME.rec --files target/satcomp`; it took 40 min on 2026-12-24 (a2e98df5).
   - Fact: SAT search | `walk=50` solved 18 of 128, 0 wrong, PAR-2 104.4 s, one run under load (2026-12-24, a2e98df5), against 23 and 22 recorded without the walk (§7.8).
   - Fact: SAT search | On 17 files, mostly ones solved without the walk, `walk=0/50/500/5000` solved 14/11/10/11 (2026-12-24, the code of a2e98df5); kissat's warm-up and a walk that sees native XORs are untried.
