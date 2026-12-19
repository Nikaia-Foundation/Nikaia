1. **Most time went to waiting**: two lower-std/build cycles at about 10 minutes each, one of them wasted by a misplaced hunk. Each `nikaia test --filter` in `packages/logic` took about 5 minutes. The whole package ran twice, because my grep did not catch `program "…" ... FAILED` lines.
2. **What I had to look up**:
   - The logic package is lowered into `crates/nikaia-std/src/compiler/lowered/logic/`, so a change in `packages/logic` needs lower-std plus a build.
   - `big_budget` can be set from the rod as `new:big_budget=N`.
   - `sv_simplex_test_le(ks, c)` means `Σk·x + c <= 0`.
   - `nikaia fmt` rewraps whole files in `packages/logic`.
3. **Checks run**: the probe, a temporary trace, rod runs, the new test, the fails-before run on a `git archive` copy with `$NIKAIA_OLD`, the package suite, the lower-std fixpoint, clippy, pre-push, and callgrind on carpark. **Wasted**: the lower-std cycle after the bad `--unidiff-zero` patch, and the second package run.
4. **Change that would have saved the most**: builder.md should say that a `packages/logic` change needs the full lower-std cycle. It should also say that `nikaia fmt` is not for package files, which are not in fmt style.
5. **Judged against docs/issues.md**:
   - `knowledge: Core | packages/logic is lowered into std (compiler/lowered/logic/), so a solver change needs lower-std, the build and LOWERED_DIGEST.`
   - `rules-gap: the issue did not say that big_work adds up across the whole query and is never reset, which is why every later check exits at the budget check.`
   - Otherwise complete. Its I7 claim, that the search stays in BigInt, held when I checked it.
6. **Traps**:
   - `Fact: Probes | In packages/logic a test program's failure prints as 'program "NAME" (...) ... FAILED', so grep the word FAILED, not '^test'.`
   - `Fact: Shared checkout | Never rebuild a file from a filtered 'git diff -U0' with 'git apply --unidiff-zero': the hunk headers carry new-file line numbers and the hunks land in the wrong place; revert unwanted hunks by exact string replacement.`
   - `Fact: Core | 'nikaia fmt' on packages/logic/src/*.nika rewraps other people's long lines; those files are not in fmt style, so leave them unformatted or revert those hunks.`
7. **For the next builder in the solver area**:
   - `Fact: Solver | The rod's knobs go in as 'solver_rod --stats new:cases=N,big_budget=M FILE' on target/solver-rod/KEY/solver_rod; the newest KEY directory is the last build.`
   - `Fact: Solver | sal/carpark-Carpark2-ausgabe-6 under callgrind (rod, cases=16384, io blocking): 347,694,752 Ir at 487bcbfa, 347,692,971 at c5e937598 (2026-12-07).`
   - `Fact: Solver | LassoRanker Fig1 4-piece at 487bcbfa (2026-12-07): unknown (overflow) 9915, 7 BigInt entries and 6 hand-backs; with big_budget=5e9 it is unknown (cases) 16384 in 6.8 s; the suspected next lever is big_entering's score, bits only against i64's coefficient times col_count.`
