1. **Time:** the one test run (a build plus three `it` tests) and waiting for it. Everything else took only a few turns.
2. **Lookups:** that 3e0235ba was older than HEAD, that 684e835b had already fixed `range_spelling`, and that `drive.log` showed 800657d3's short checks green, including all of `it`.
3. **Checks:** the three-test rerun only confirmed what `drive.log` already showed, so it was largely redundant. No other check ran.
4. **Best change:** the driver should not start QA on a mark-check result when a later HEAD that contains that commit has passed the same checks. Failing that, the QA brief should say to compare the input's SHA with HEAD and `drive.log` first.
5. **What the input lacked:**
   - `rules-gap`: `qa-input.txt` did not say that the checked commit was behind HEAD, or that HEAD had since passed its own short checks.
6. `Fact: Core | A "CHECK <sha> red, no mark" result can arrive long after HEAD has moved on: before rerunning anything, search drive.log for a later "SUITE <head> short checks green" and a "qa done" line that already fixed it (800657d3, 2026-12-26).`
7. `Fact: none`
