1. **Most turns.** I spent about 40 turns trying to find out why `sage2` flipped. A bisect over `packages/logic` archive copies found the two flip points. After that I chased where the old answer's `walk` path came from. My path-marker edits in the old copy never showed in the rod output, and that dead end cost the most.
2. **Looked up.**
   - What the budget of 1024 cases means, and how `sv_strategy_run` splits it into walk-first, pre-pass, search and walk-after.
   - How `scripts/solver.nika run` builds and keys the rod.
   - Which parameters `--engine` accepts. `new:lineality=none` is refused, so I patched the source instead.
   - Where the rod prints its path.
   The brief could have named `docs/solver-research.md` and `packages/logic/src/sv_strategy.nika` as the area.
3. **Checks.**
   - Useful: `git diff origin/develop HEAD -- packages tests/solver` (the batch does not touch the solver), the single-file runs, and `try.sh` and `none.sh`, which bisected over `git archive` copies.
   - Wasted: the `eprintln` and path-marker debugging, the quarter-reserve experiment, and one `git log` over `packages/logic` that printed about 150 lines.
4. **One change.** Make `qa-input.txt` start with a blame line: the first commit that turned each failing test red, with the lane that owns it. `develop-blamed.txt` exists, but I did not read it until late. QA could then end at once with the commit and a `Needs:` for the owning lane, instead of bisecting.
5. **What the issue lacked.**
   - `rules-gap`: the input gave no per-test bisect of the first bad commit.
   - `knowledge: Core | develop was already red from other lanes' commits; check develop-blamed.txt first.`
6. **Traps.**
   - `Fact: Scripts | scripts/solver.nika run on a git archive copy builds a rod per source key, but a marker edit in a path string did not show in the output; verify an edit reaches the binary before trusting a debug run.`
   - `Fact: Scripts | The rod's stderr (eprintln) is not shown; pass debug values through the path string, which is printed after "/".`
   - `Fact: Core | The solver "work" can exceed lg_budget cases, so the walk-after's rest = budget.cases - run.work goes negative and the walk is skipped.` This is unconfirmed; I saw only the numbers.
7. **Topic section (solver).**
   - `Fact: solver | Files: packages/logic/src/sv_strategy.nika (sv_strategy_run, sv_strategy_lineality, sv_strategy_turns), tests/solver/exact; measure with 'nikaia run scripts/solver.nika -- run FILE' (about 50 s per rod build).`
   - `Fact: solver | 2026-12-19, HEAD eac309026: sage2 is 'unknown (cases) 217246/walk+lineality'; with lineality none it is 'unknown 6700/walk'; the expectation is 'refuted 9780/walk' (last true at 40aa36d18).`
   - `Fact: solver | 2026-12-19: bisect with lineality none: 7caa5b923 and fca3aa72d refuted; b3cdc7065 and 506ae820c unknown.`
