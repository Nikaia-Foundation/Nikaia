1. **Cost:** waiting on background builds and gates, then profiling `check.gate`; the disk-full log hid that only one overrun (+2.03 % per token) was real.
2. **Lookups:** that `origin/red/batchE` already held the warnings fix, what set the perf baseline and its token count, and how the driver picks the "changed tests".
3. **Checks:** ledgers, perfgate, the targeted tests, unproved, pre-push and clippy were all useful. The first perf rerun before profiling was needed; a few `sleep` and empty-output reads were wasted.
4. **One change:** have the driver check free disk before the short checks and report a full disk as its own red step, not as build failures.
5. **Issue (QA input):**
   - `rules-gap`: it did not say the disk was full, although the log was mostly ENOSPC.
   - `rules-gap`: the step list named three red steps and left out the red warnings step.
   - `knowledge: Core | Before diagnosing a red batch, fetch origin/red/* and check whether the red lane has already fixed it.`
6. **Traps:**
   - `Fact: Core | A short-check log full of "No space left on device" can hide a real red behind it: free /tmp/qa-* and target/*/incremental, then rerun each step before judging it.`
   - `Fact: Core | A merge is committed with plain git commit, and a fix after it goes through commit.nika, with lowered.rs staged in the merge as the merge-only fixpoint.`
7. **Work area:**
   - `Fact: CI and caches | perfgate check.gate (check --bounds benches/compile/gate.frozen, callgrind x86_64) was 1076390130 before and 1073420700 after d9790e12 (2026-12-23), 37230.18 per token against the baseline's 36589.05 (+1.75 %, limit 2 %).`
   - `Fact: CI and caches | Profile it with env -i and NIKAIA_FRESH_WALKS=1 under valgrind --tool=callgrind, since a shell's 200 variables inflate getenv (6.6 M instead of 1.3 M for logic::sv_count; 2026-12-23, dda5a0c268 plus the red/batchE merge).`
   - `Fact: CI and caches | Unclaimed waste in the same profile: sv_count reads NIKAIA_BOUNDS_COUNT 3,467 times (1.32 M of 1076 M), and bounds::Digest hashing takes about 19 M (2026-12-23, same tree).`
