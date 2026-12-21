1. **Most cost:** getting at the solver's private fields. The rod could not read `SvSat`, so I built a scratch copy of the package with a driver (three builds of about 1 minute each). Two refusals cost turns along the way: `Vec.capacity()` (NK1171) and `source.len()` (NK1383). Running a command with a `--stats` argument from `process::run` was also refused, which cost one script rewrite.
2. **Looked up:**
   - The CNF path, which runs through `sv_sat_xor_tuned`, not `sv_pre` or `sv_elim`.
   - The rod's xor settings: rows 300, gather 5, concat 12.
   - That kissat's default build has no `search_propagations` counter, so its probing propagations cannot be split out.
   - That kissat's learned-clause size appears only in the `size` column of `kissat -v`.
3. **Checks:**
   - Run: native peak runs, `VmHWM` runs on the scratch copy, callgrind on ours and kissat (30k conflicts and 0 conflicts), and pre-push.
   - Wasted: the first round of 60 s runs that kill the process (they print no counters), and one kissat stats grep that found nothing.
4. **One change to builder.md:** "Measuring an internal of `packages/logic` without a hook means a `git archive` copy plus a driver project with `[build.x86_64-linux] opt-level = 3` and `NIKAIA_CAP_LINTS=allow`; read `/proc/self/status` `VmHWM` between phases."
5. **What the issue lacked:**
   - `wrong I7`: the issue says `sv_dimacs_line_with` runs `sv_pre` and `sv_elim`; it does not.
   - `broke I5`: it assumed propagation costs more per propagation than kissat's; ours is at or under kissat's on two of the three files.
   - `rules-gap`: it asked for capacities, which Nikaia cannot read.
   - `knowledge: Measuring | kissat 4.0.5's default build prints only the combined propagations count, and its average learned-clause size is the size column of kissat -v.`
6. **Traps:**
   - `Fact: Core | Vec has no capacity() in Nikaia (NK1171), so a byte count from Nikaia is length times element size.`
   - `Fact: Measuring | A child's max_rss_kib from process::run includes the runner's fork floor, while VmHWM read inside the measured process after exec has none.`
7. **For the next builder in this area:**
   - `Fact: Measuring | SAT core peak (2026-12-20, ac7a3a5a9): the proof log's SvSteps.words holds 88-94 % on bitvector, hardware-verification and termination-analysis, and the arena under 2 % (docs/solver-research.md 7.1).`
   - `Fact: Measuring | Instructions per propagation at 30k conflicts (2026-12-20, ac7a3a5a9): ours 575/649/772, kissat 1133/577/983; propagate_clauses takes 58-61 % of the search.`
   - `Fact: Measuring | Ours' conflicts in about 60 s (2026-12-20, ac7a3a5a9): 450k bitvector, 880k hardware-verification, 650k termination-analysis; kissat answers at 451,616, 519,363 and 34,100.`
   - `Fact: Measuring | The rod builds with nikaia run scripts/solver.nika -- build into target/solver-rod/<key>/solver_rod, and solver_rod --stats xor:budget=N FILE stops at N conflicts with counters.`
