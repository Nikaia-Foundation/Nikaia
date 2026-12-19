1. **Most time:** the solver runs. The before run first failed on a symlinked file. The `--cases 1048576` run then hit the default 60 s wall clock and had to be rerun with `--timeout 900`. A wrong turn cost a little too: `nikaia fmt` on `sv_simplex.nika` reformatted unrelated lines, so I rebuilt the file from HEAD with only my edits.
2. **Looked up:** how to run the rod on a `git archive` copy for a before figure. `$NIKAIA` now refuses an absolute path, though Core still shows one. I also had to find out which ledger files a `packages/logic` commit carries (derived, contracts, proofs, not the lock).
3. **Checks:** the filtered test (several runs to set the expected figures), the fails-before run, the whole package test, pre-push twice and four solver runs. Wasted: the first before run (symlink refused) and the 60 s after run.
4. **Change that would save most:** in Core's solver line, say that `--cases` above about 300k needs `--timeout 0` or a large `--timeout`, and give a before-figure recipe: copy the `.smt2` into the archive tree, then run there with the binary linked as `target/fast/nikaia`.
5. **What the issue lacked:**
   - `knowledge: Core | proving Fig1 4-piece needs 340960 cases, so the issue's --cases 131072 probe can only end in unknown (cases), never proved.`
   - Otherwise complete.
6. **Traps:**
   - `Fact: Core | $NIKAIA must be relative to the working directory (ADR-raw-sinks-1 D18), so for a git archive copy link the checkout's binary as <copy>/target/fast/nikaia instead of setting $NIKAIA.`
   - `Fact: Core | scripts/solver.nika run refuses an .smt2 reached through a symlink out of its tree ("the name leaves the root it was given"), so copy the file in.`
   - `Fact: Core | packages/logic/*.nika are not in nikaia fmt's style, so fmt rewrites unrelated lines there and must not be run on them.`
   - `Fact: Core | a run with --cases but no --timeout still stops at 60 s wall clock and prints unknown (timeout) -1.`
7. **For the next builder in the solver area:**
   - `Fact: Solver | the BigInt budget is per stage since #3445: big_enter in packages/logic/src/sv_simplex.nika sets big_work to 0, and big_feasible holds the budget test.`
   - `Fact: Solver | Fig1 4-piece (LassoRanker), default big_budget, 2026-12-07: before (HEAD 0dfa2a7e6) unknown (overflow) 36759 with 18 overflows; after (f92c457a) unknown (cases) 131072, and proved 340960 with --cases 1048576 --timeout 900 (730 overflows, about 90 s).`
   - `Fact: Solver | target/smtlib/qflra/LassoRanker holds only the Fig1 4-piece file locally, so the set's counts are that file's counts.`
