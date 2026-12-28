1. **Most time:** measuring (callgrind on three files, alternating rate rounds against kissat), then waiting: the package test about 10 minutes, pre-push about 10 minutes. I left the memory item because I had planned for a 25-minute test.
2. **Looked up:** how to print bounds for one file (`nikaia check --bounds F.nika`; I first tried `nikaia bounds`), who holds which clause copy in `sv_stream.nika`, and what #5520 and #5521 cover.
3. **Checks:** solver rod builds, callgrind, rates, `--bounds`, warnings, package test, pre-push, dry run. Wasted: a peak-memory reading through Python, whose own 13 MB hides the small files' figures. The first unproved count was also wasted, since `packages/logic` has no such ledger.
4. **One change to the brief:** give the package test's current duration (about 10 minutes, not 25) and say to run pre-push in the background at once.
5. **What the issue lacked:**
   - `rules-gap`: a goal in propagations per second names no run length or noise margin; termination-analysis gives 0.71 over 450,000 conflicts and 1.04 over kissat's 34,100.
   - `knowledge: Ledger and bounds proofs | #5520 and #5521 do not reach a list lent mut, nor one that no method of its owner indexes with.`
6. **Traps:**
   - Fact: Core | Never `pkill -f` a script name, since the driver may run the identical command; kill your own processes by pid.
   - Fact: Ledger and bounds proofs | `packages/logic` has no `nikaia.unproved`; count with `nikaia build --bounds 2>/dev/null | grep 'bounds in .*sv_sat.nika'` run in the package.
7. **For the next builder:**
   - Fact: SAT core | Key files are `packages/logic/src/sv_sat.nika` (search), `sv_stream.nika` (checker beside the search) and `sv_inproc.nika` (elimination); the figures are in `docs/solver-research.md` §7.11.
   - Fact: SAT core | Measure with `valgrind --tool=callgrind target/solver-rod/<hash>/solver_rod --stats xor:budget=30000 FILE`; the search is unchanged when the stats lines are identical.
   - Fact: SAT core | Whole runs to 30,000 conflicts take 9,751 M / 13,959 M / 4,932 M Ir on bitvector / hardware-verification / termination-analysis (2026-12-27, a2f43ab9).
   - Fact: SAT core | hardware-verification peaks at 46.1 MiB against kissat's 27.4 (2026-12-27, a2f43ab9); an untested idea is to let the checker read input clauses from the clauses as read, not from its 5 MB copy.
   - Fact: SAT core | kissat's rate on hardware-verification moved from 12.9 to 15.0 M/s between two rounds on 2026-12-27, so compare only runs of one round.
