1. **Biggest cost:** confirming the red steps were stale. It took a cold `packages/logic` build (1m25 wall, 5 min CPU) and reading the large `qa-input.txt` and `workgate.nika` output.
2. **Lookups:** which commit the red check ran on and what had landed on the lane since, how `workgate.nika` sums `WORK` lines, and how to get a log without the full ledger sweep.
3. **Checks:** `range_spelling::` (6 passed) and `workgate.nika` on a one-package log. The second is weaker than the driver's sweep, so its "green" alone proves little; the verdict rests on comparing per-build `asks`. The `cargo build` was a no-op (0.09 s).
4. **Most useful change:** have the driver put `git log <checked-sha>..HEAD --oneline` for the failing files into `qa-input.txt`, or rerun the failed cheap steps on HEAD before starting QA.
5. **Missing from the input:**
   - `rules-gap`: the input did not say that HEAD had moved past the checked commit `54fc869d`.
   - `rules-gap`: the work gate step printed only `red <file>` in its summary, without the walks and asks against the baseline beside it.
6. **Traps:**
   - `Fact: Core | A QA input's red check may be older than HEAD (a restart or a later merge), so run git log <checked-sha>..HEAD on the failing files before fixing anything.`
7. **Work area:**
   - `Fact: Ledger and bounds proofs | benches/work.baseline records each file's sum over the whole ledgers sweep, so workgate.nika printing green on a one-package log does not show the sweep is green (c06eda3b, 2026-12-25).`
   - `Fact: Ledger and bounds proofs | A cold build --locked of packages/logic alone, from a git archive copy with crates/ symlinked and its own NIKAIA_CACHE_DIR and NIKAIA_WORK_LOG, takes 1m25 wall (c06eda3b, 2026-12-25).`
   - `Fact: Ledger and bounds proofs | In that one build, sv_sat.nika's five WORK lines sum to 5402 walks and 19656 asks (c06eda3b, 2026-12-25).`
