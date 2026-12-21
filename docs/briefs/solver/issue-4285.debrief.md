1. **Most cost:** keeping the new table's decisions exactly equal to the old code (the step counts in the tests must not change). After that, measuring the old code: `solver.nika run` refuses benchmarks outside its working directory, and a symlink fails too, so I copied the smtlib tree into the git-archive copy. Each `nikaia check` of `sv_elim.nika` also took about 1.5 minutes.
2. **Looked up that the brief could have handed me:**
   - the rod's command line (`new:cases=1099511627776`) and where the rod lives (`target/solver-rod/<key>/`);
   - that `solver.nika run` with no case cap differs from running the rod directly;
   - that a pure function cannot `eprintln` (NK2605), so a temporary trace needs another channel;
   - the names of the five slowest SMPT files behind the 317 G figure.
3. **Checks:**
   - Useful: the `elim` filter tests, the fails-before chain test, the whole package test, the QF_LIA run on old and new code, the single-file timings, the callgrind runs, and the cap-returns-unknown check.
   - Wasted: the first old SMPT run (path refused), the `eprintln` trace build (NK2605), and timeouts in the batch caused by load from other agents.
4. **One change:** a Done-when figure should name its files and its measure command, and say how much of it sits in the function the issue changes. "Five slowest" changes as soon as the code gets faster.
5. **What the issue lacked:**
   - `broke I5`: the "five slowest SMPT files under 100 G" bound names neither the files nor the command, and most of that cost is outside the elimination.
   - `rules-gap`: no rule asks that a cost target count only the code the issue changes.
   - `knowledge: Core | solver.nika run accepts only benchmark paths below its working directory, and a symlink fails with "the name leaves the root".`
6. Traps the next builder will meet:
   - `Fact: Core | A pure logic function cannot eprintln (NK2605); to check a cap stop, make the cap return SvChecked::Unknown for a moment and compare the rod's answer lines.`
   - `Fact: Core | Timeouts at 10 s in a solver.nika batch are noisy under load from other agents; time a lost file alone with the rod before calling it lost.`
7. What the next builder in this area needs first:
   - `Fact: Solver | Measure one file with valgrind --tool=callgrind target/solver-rod/<key>/solver_rod new:cases=1099511627776 FILE.smt2; the key is the newest directory after solver.nika build.`
   - `Fact: Solver | 2026-12-20, commit 18788dee9: the five slowest SMPT files total 117.9 G (SharedMemory-000050-RF 33.9, RwMutex-r0010w0500-RF 38.5, Referendum-1000-RC 19.4, RwMutex-r0010w1000-RF 18.3, RwMutex-r0010w0500-RC 7.8); sv_eliminate is about 10 G of it.`
   - `Fact: Solver | 2026-12-20, commit 18788dee9: lg_contradictory_at (logic_lia.nika) spends 23.6 G in its own code on SharedMemory-000050-RF and 16.8 G on RwMutex-r0010w0500-RF; SvReplay::step costs 10.8 G on RwMutex-r0010w1000-RF.`
   - `Fact: Solver | 2026-12-20, commit 18788dee9: BART-PT-030-RF-00 counts 6.3 G under callgrind (67.5 G before); compare gives ours 534 ms, z3 553 ms.`
