1. **Most cost:** waiting on long runs. The whole-package test took about 20 min, the QF_LIA compare about 30 min, and callgrind runs went on top. The stats pins also cost turns: three in-source test pins only show `assert failed`, so I had to add a temporary `println`, and my first edit put it in the wrong test.
2. **Looked up:** how to make the rod print its stderr (run the built binary directly); `fmt --check` in place, since a `/tmp` copy misses the package's line width; that pre-push wants the package ledgers rebuilt with `nikaia build` and staged; and #3901's recorded z3/cvc5 runs, found by chance in `target/issue-3901/qflia.runs`.
3. **Checks:**
   - Useful: the entry trace on the three nets, the fails-before run on a `git archive` copy, callgrind on BART-030, the package suite, and compare with the recorded runs.
   - Wasted: the pinned `fmt` on `/tmp` copies, the first unstaged-ledger pre-push run, and the timing/callgrind runs on RwMutex. That file sits on the 10 s limit, so it was a false loss.
4. **One change:** the brief should say "a change to `--stats` text re-pins the stats lines: bless with `nikaia test --bless --filter`. In-source test pins show no diff: print `out` before the assert." It should also say "stage `packages/logic/nikaia.*` after `nikaia build`".
5. **Issue:**
   - `rules-gap`: the issue named no baseline record for compare's "no lost file". #3901's `qflia.runs` from the same day was the baseline, and a pointer to it would have saved a guess.
   - `rules-gap`: no rule asks for a file's distance from the time limit. RwMutex-PT-r0010w1000-RF-00 took 8.2 s against a 10 s limit, so it flips under load.
   - Otherwise `complete`.
6. Traps the next builder will meet:
   - `Fact: Core | nikaia fmt on a copy outside the package uses the default width and reports false diffs: run nikaia fmt --check FILE inside the package.`
   - `Fact: Core | pre-push turns derived red after any package source change until cd packages/X && nikaia build has run and its nikaia.* ledgers are staged.`
   - `Fact: Core | the join on PATH is benches/overlap's binary, not coreutils join: use paste or awk.`
7. For the next solver builder:
   - `Fact: Solver | scripts/solver.nika compare --runs FILE takes recorded z3/cvc5 lines (grep -v '^ours' of a record) and runs only ours: QF_LIA, 581 files, about 30 min, 2026-12-20, e9ec4b04.`
   - `Fact: Solver | callgrind of the rod on BART-PT-030-RF-00 new:cases=1099511627776: 26.6 G, refuted 184 (67.5 G before), 2026-12-20, e9ec4b04.`
   - `Fact: Solver | RwMutex-PT-r0010w1000-RF-00 takes 8.3-9.6 s (85.5 G) against compare's 10 s limit, so it flips to timeout under load, 2026-12-20, e9ec4b04.`
   - `Fact: Solver | rod --stats prints ", eliminations N" (sv_eliminate runs) since e9ec4b04, 2026-12-20.`
