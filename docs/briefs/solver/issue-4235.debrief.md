1. **Most turns:** finding out why Referendum-0500 still timed out after the pivot fix. The cause was about 0.4 s of full exact elimination per decision, and finding it took callgrind plus several suite runs. Second came the step-3 regression: my bound propagation broke the model check on the MULTIPLIER files, and only the whole QF_LIA run showed it.
2. **Looked up:** the SvBook step API (`combine`, `round`, `farkas`), the FM bounds budget in `lg_contradictory` (logic_lia.nika), how to build and run the solver rod, and how to see the stdout of an in-file test.
3. **Checks run:** QF_LIA whole three times, callgrind on Referendum-0200 and -0500, the four files with peak memory, the package tests four times. Wasted: the second whole-suite run, which kept the bad step 3, and one package run that failed only on expectations I had not yet updated.
4. **One change:** the brief should say to run the whole QF_LIA suite right after the first remedy that passes the target files, before writing the tests. A presolve change breaks models in unrelated families.
5. **What the issue lacked:**
   - `wrong I5`: the table had both RwMutex-r0500w0010 files as unanswered, but HEAD ac1d4b73's rod already refutes them in 0.1 s.
   - `rules-gap`: no rule asks an issue to name its neighbours at the time limit. Referendum-1000-RC took 9.99 s at HEAD and is lost now.
   - `knowledge: Core | nikaia test prints no stdout for a passing in-file test`: to see its output, insert a println plus assert(false) and remove them afterwards.
6. **Traps:**
   - `Fact: Core | the pinned nikaia fmt rewraps untouched lines in packages/logic/src/sv_elim.nika, so format a scratch copy and take only your own hunks.`
   - `Fact: Core | the coreutils join on PATH is shadowed by a broken binary; compare result files with python3 -I.`
   - `Fact: Ledger and bounds proofs | a change in packages/logic regenerates nikaia.contracts, nikaia.derived, nikaia.lock and nikaia.proofs; commit them with the change.`
7. **For the next builder in this area:**
   - `Fact: Solver | build the rod with nikaia run scripts/solver.nika -- build, run it as solver_rod [--stats] new FILE, and run the suite with nikaia run scripts/solver.nika -- run --timeout 10 target/smtlib/qflia.`
   - `Fact: Solver | QF_LIA (--timeout 10): 543/581 solved, 0 wrong, at b72583e0 (2026-12-20); HEAD ac1d4b73 solved 542.`
   - `Fact: Solver | Referendum-1000-RF: 1.01 s, 33 MiB at b72583e0 (2026-12-20), against 8.2 s and 3050 MiB at ac1d4b73.`
   - `Fact: Solver | Referendum RC nets of 700 voters or more end unknown (bounds) at lg_contradictory's budget of 4096 bounds, on ac1d4b73 and b72583e0 alike (2026-12-20); 500 voters still proves.`
