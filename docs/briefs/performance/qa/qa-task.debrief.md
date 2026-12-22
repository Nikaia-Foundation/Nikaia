1. **Most time:** measuring which code added the work (about eight builds with other `std` trees and winnow pins). The cause was the shell's environment, and `env -i` on one binary would have shown that in one run.
2. **Looked up:** that the fix already sat on `queue/bugs-2` (`a3c3ec96bd`), that CI job logs return HTTP 404 here, and how to build one program against another `std` or pin.
3. **Checks:** the two perfgate tests, the driver's `--only` gate and pre-push were all needed. The hand-built pin comparisons and the baseline-`std` build didn't affect the fix.
4. **One change to the QA brief:** "For a red perf row, first count the same binary under `env -i`, then run `git log --all --grep` on the row's name for a fix on another branch."
5. **Issue:** `rules-gap` (there was no issue, and the QA input didn't say that `queue/bugs-2` already held a fix for this red row).
6. `Fact: Core | A perf row that is red by about 1% can come from the environment alone (200 variables cost brc.nikaia 0.96%, 2026-12-22), so compare with env -i before bisecting.`
6. `Fact: Core | Before fixing a red step, run git log --all --grep for it, since another lane's queue ref may already hold the fix.`
7. `Fact: CI and caches | brc.nikaia on x86 callgrind at 10d49ea8, 2026-12-22: 16,145,250 through the gate (baseline 16,120,481, limit 1%).`
7. `Fact: CI and caches | winnow-grammar pin f148143 costs brc.nikaia 58,575 instructions (+0.36%) against 43ff9cd (hand build on 10e920933d, 2026-12-22).`
7. `Fact: CI and caches | Re-run only the red perf rows with nikaia run scripts/perfgate.nika -- --only brc.nikaia,check.gate,check.chain.`
