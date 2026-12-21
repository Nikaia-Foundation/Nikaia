1. **What cost the most:** the #4071 sample measurement. Each run takes about 45 min, and the session ended in the middle of the sym-on run, so I ran it again. Before that, the weak lex-leader-only breaking strategy took one full build-and-run round before I switched to exclusive units through σ and σ⁻¹. The first package check also hit its 15-minute timeout; it was slow, not wrong.
2. **What I had to look up:** ADR-solver-proof-rules-v1 D3 (the substitution rule); the proof log's text form (`sv_ask` letters); how the rod's xor line takes settings (`sv_rod_line`); `scripts/solver.nika`'s `compare --sat` and its refusal of files outside the repository; and that test programs run only through `nikaia test`, never `nikaia run`.
3. **Checks:** I ran the new test with a filter, the whole package once (129 passed), pre-push, `nikaia check` on solver.nika, the PHP 10 and 12 runs on the rod binary with and without `sym`, and both sample runs. Wasted: the timed-out first package check and the killed sym-on run.
4. **The change that would have saved the most:** the brief could give the sample-run command, its expected wall time (about 45 min per setting, 128 files, `--jobs 3`), and the rod binary path (`target/solver-rod/<key>/solver_rod --stats ENGINE FILE`) for single-file stats.
5. **What the issue lacked:**
   - `rules-gap`: there was no way to pass engine settings to `compare --sat`; I had to add `--settings`.
   - `knowledge: Core | nikaia check of packages/logic takes 2 to 7 minutes cold, so a 15-minute timeout on the first check is the floor, not slack.`
   - `wrong I3`: the issue names an `SvParams` option, but the rod switches its engines by settings in the xor line.
6. **Traps the next builder will meet:**
   - `Fact: Core | A test program in a package's tests/ is refused by nikaia run; run it with nikaia test --filter NAME.`
   - `Fact: Core | scripts/solver.nika refuses .cnf files outside the repository; put scratch instances under target/.`
   - `Fact: Core | Editing a logic .nika during a compare run changes the rod key, so the next run rebuilds the rod.`
7. **For the next builder in this area:**
   - `Fact: Solver research | compare --sat --timeout 60 --jobs 3 --files [--settings sym=N] target/satcomp, 2026-12-21 on 7c3d351f plus #4448 (committed as ef9d07d5): off 14 solved, PAR-2 108.2 s; sym=100000000 13 solved, PAR-2 109.0 s; 0 wrong in both.`
   - `Fact: Solver research | Pigeonhole 12-into-11, 2026-12-21, rod built from ef9d07d5's tree: sym on 338 ms with 2291 conflicts and 49 breaks; off no answer within 60 s. PHP 10-into-9 off: 12.5 s with 228 682 conflicts.`
   - `Fact: Solver research | 2026-12-21, rod built from ef9d07d5's tree: of the 14 solved sample files, only one scheduling file gets symmetry breaks (13), so better generators or an earlier stop pay more than better breaks.`
