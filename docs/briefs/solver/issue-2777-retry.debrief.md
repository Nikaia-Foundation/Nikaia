1. **Most cost:** the two measuring runs: the `check --bounds --bounds-trace 809` of `packages/logic` took 8m18s, and the `lower-std --bounds` took 3m30s. The retry brief did not say that #3259's commit (`73e19c879`) had already closed the gap, so the first trace was the only way to find out.
2. **Looked up:** the previous report and debrief of #2777, and `git log` to find `73e19c879` (Fixes #3259). The brief could have listed the later commits that touched the same lines, not only those that name #2777.
3. **Checks:**
   - Useful: the trace of 809, which settled 809, 951 and the `value` rule in one run.
   - Partly wasted: the `lower-std --bounds` run. No binary from before the fix was kept, so I could not diff its sites.
4. **One change:** a retry brief should first run the issue's probe on HEAD, and say "already passes since <commit>" when it does.
5. **Issue judged:**
   - `broke I7`: the cause was marked "not found yet" with no check named that would settle it.
   - `rules-gap`: a retry gets no note that another issue (#3259) was filed for the same remaining sites and fixed them.
6. **Traps:**
   - `Fact: Core | Before building a retry, run its Done-when probe on HEAD: another issue's fix may already have closed it (#2777 was closed in effect by #3259's commit 73e19c879).`
   - `Fact: Prover | target/bins keeps only recent driver binaries, so a site-by-site lower-std --bounds diff against a commit older than them needs a cold build; record the diff in the fixing commit's own run.`
7. **First facts for the work area:**
   - `Fact: Prover | check --bounds packages/logic/src/sv_sat.nika took 8m18s on 2026-12-07 (d7431a481): sv_sat.nika 93/159 indexes, 82/132 operations, 809 and 951 proved.`
   - `Fact: Prover | lower-std --bounds --asserts on 2026-12-07 (d7431a481): 3801/4790 indexes, 1831/2763 operations, 276 files, 3m30s wall.`
