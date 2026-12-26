1. **Most time:** the 39-minute re-run of the square growth, which I added myself to check the "at least 25" threshold. After that, waiting on a package rebuild because pre-push turned `derived` red.
2. **Looked up:** whether `lin.log` had finished (the brief did not know yet); that the quad tree matched develop's `sv_sat.nika`; kissat's `modeint` default (not in run 1's copied source, so I wrote "our `mode_init`, 1000" instead).
3. **Checks:** `nikaia fmt --check`, pre-push twice, the package build, the commit dry run. The first pre-push only found the stale ledger. The re-run showed the threshold is noise; it was not wasted, but it was costly.
4. **One change:** builder.md should say that a comment-only edit to a package `.nika` still changes `nikaia.derived` and `nikaia.lock`, so run `nikaia build` in the package before pre-push.
5. **What the issue lacked:**
   - `broke I5`: *Done when* sets an exact count (25 solved) taken from one wall-time run. The same code gives 23 to 25, so it should ask for the property instead (the kept growth solves the most, with 0 wrong).
   - `wrong I7`: none; the cause was correctly left unmarked.
   - `knowledge: Measuring | one compare --sat sweep of 128 files at 60 s with --jobs 3 takes about 40 minutes of wall time, so one per tool call.`

6. Traps:
   - Fact: Core | A comment-only edit to a `packages/*/src/*.nika` turns pre-push's `derived` check red; run `nikaia build` in the package and commit `nikaia.derived` and `nikaia.lock` with it.
   - Fact: Measuring | The solved count of `compare --sat` on the 128-file sample moves by one or two files between runs of the same code, so a gap that small between variants is noise.

7. Work area:
   - Fact: SAT search | The mode length is set in `switch_mode` and `mode_due` in `packages/logic/src/sv_sat.nika`, measured with `nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --files target/satcomp`.
   - Fact: SAT search | Growth of the later modes, 2026-12-21, on eacf3a6f9's search, 0 wrong in every run: square 24 solved (PAR-2 100.7 s), kissat 4.0.5 22 (102.3 s), constant 19 (104.4 s), linear 15 (107.5 s); a square re-run at 589436b81 gave 23 (101.3 s).
   - Fact: SAT search | Run 1 left kissat 4.0.5's mode.c in its scratchpad (`/tmp/claude-0/s/958043760465/scratchpad/issue-4470/k/`); the focused round's length there is `modeint * n * log10(n+9)^4` conflicts.
