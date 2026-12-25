1. **Most cost:** finding the benchmark file. `target/smtlib` was missing. I tried raw URLs and the GitHub API (no access), then cloned three SMT-LIB submission repos before I found the file in the vik corpus. After that, the solver runs (about 2 min each) and finding a case budget that fails on the old code.
2. **Looked up:** where the LassoRanker file comes from, the commit that already fixed it (#3445, `big_enter`), and how package tests read `smtlib/*.smt2`. The brief could have given all three.
3. **Checks:** the Found's command (useful), the default-budget `run` (showed `run`'s default is only about 1000 cases, which I needed for the Deviation), the 2M-case proof, the package test, the fails-before run with the reset removed, and pre-push. Wasted: the first fails-before run at 40,000 cases (below the old cutoff, so it proved nothing) and the three submission-repo clones.
4. **One change:** when a solver issue names a `target/smtlib` file, the brief should give its source repo and path, or a copy in the repo.
5. **What the issue lacked:**
   - `broke I13`: the fix had already landed under #3445, and the comment closed #3435 as the duplicate instead of this issue.
   - `broke I5`: "within the default budgets" names no number, but the proof needs about 778,000 cases and `run`'s default is about 1000.
   - `knowledge: Core | a file the issue names under target/smtlib/qflra/<family>/ may be absent from the checkout and come from no source fetch lists; vik's corpus/QF_LRA/smt-lib holds SMT-LIB 2025 files unchanged.`
6. `Fact: Core | target/smtlib is not in the checkout; scripts/solver.nika fetch fills it, and LassoRanker QF_LRA files are in github.com/epfl-lara/vik, corpus/QF_LRA/smt-lib/SV-COMP__<name>, which a blobless clone plus git show reads in seconds.`
   `Fact: Core | a packages/logic test runs its package from source, so a temporary change in src/*.nika gives a fails-before run without lower-std or a build.`
7. `Fact: Solver | LassoRanker Fig1 4-piece (packages/logic/tests/smtlib/lasso_fig1_4piece.smt2) is proved 777593 at --cases 2000000 in 2 m 18 s, default big_budget (2026-12-20, HEAD 5645cc981).`
   `Fact: Solver | with the old whole-query big_budget, the same file gives unknown (overflow) at 100,550 cases with 18 overflows; with per-stage budgets it gives unknown (cases) 131072 with 29 overflows (2026-12-20, 202895a7).`
