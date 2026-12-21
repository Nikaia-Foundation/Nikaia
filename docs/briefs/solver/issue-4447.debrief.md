1. **Most time:** the two sample runs (about 2 × 50 min, one after the other), then each `nikaia check` or test of `packages/logic` (about 2.5 min each, since it re-checks the whole package). My own slip cost a few turns: I wrote a valid `Define` log that had no empty clause, and the checker said so. A `tail -15 f1 f2` at the end of my measure script made the background task report a failure.
2. **Looked up:** the step and log text forms (`sv_step_text`, `sv_step_from`); how the log numbers entries (`add` with `made`, `Delete` makes 0); the rod's `--stats ENGINE FILE` interface; the measure command and its record format; and that no exporter of `SvStep` exists. The brief could have named the template commit ef9d07d57 (`sym=N`, `Substitute`), since every piece of this run followed it.
3. **Checks run:** `nikaia check` ×3, the filtered test ×3 (the first run without `--bless` was wasted: with no `.stdout` it just says "ok"), `fmt`, the whole package once, `pre-push`, the off/on sample runs, and rod `--stats` on the files the runs solved. None else wasted.
4. **One change:** tell builders in the logic package that a new test program passes with no `.stdout` until it is blessed, so run `--bless` first and read the output.
5. **What the issue lacked:**
   - `wrong I3`: item 2 assumes DRAT/LRAT/Alethe exporters of `SvStep`; `packages/logic` has none.
   - `wrong I3`: item 3 names `SvParams`, but the DIMACS/xor path the sample runs reads rod settings (`sym=N`, `bva=N`).
   - `knowledge: Core | sv_check rejects a log that ends without the empty clause, so a checker test of a single rule needs a full refutation.`
6. **Traps:**
   - `Fact: Core | In a package, nikaia test --filter NAME passes a new program that has no .stdout; run it with --bless to see and keep its output.`
   - `Fact: Core | In packages/logic, nikaia check needs a FILE argument (nikaia check src/X.nika) and checks the whole package, about 2 minutes.`
   - `Fact: Core | Every logic commit includes the regenerated nikaia.contracts, nikaia.derived, nikaia.lock and nikaia.proofs (see ef9d07d57).`
7. **Solver work area:**
   - `Fact: Solver | Measure: nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --record target/research/X.rec [--settings S] --files target/satcomp; per-file counters: target/solver-rod/<newest>/solver_rod --stats xor:S FILE.cnf.`
   - `Fact: Solver | 2026-12-21, ef9d07d5 plus #4447: off 13 solved, PAR-2 108.8 s; bva=10000000 11 solved, PAR-2 110.7 s; 0 wrong in both.`
   - `Fact: Solver | 2026-12-21, 68cfc425: school-timetabling/1d18837c sits at the 60 s limit (59.0 s in the #4448 run, a timeout in the #4447 run), so an off figure of 13 or 14 solved is noise.`
