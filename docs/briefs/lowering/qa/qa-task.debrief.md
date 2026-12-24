1. **Cost:** waiting for the one background run (fast build, clippy, ledger check, perf gate). The diagnosis took two calls, because every red step said `No space left on device`.
2. **Lookups:** only free disk space, the tree state and the two batch reports. No ADRs or language questions.
3. **Checks:**
   - Clippy, `ledgers.nika --check` and the five-row perf gate all passed, and none was wasted.
   - I did not run the work gate, which the red run had skipped for lack of a green check log. The report does not say so; the driver's rerun has to cover it.
4. **One change:** the driver should check free space before its short checks and treat `os error 28` as an infrastructure error (free space, rerun) instead of starting a QA agent.
5. **Issue:** there was no issue; this was a QA run from `qa-task.md`, so `complete`. `rules-gap`: the input did not give free disk space at the time of the failure or what was filling the disk, so the cause of the fill is still unknown.
6. Fact: Core | A red short check whose steps all say `No space left on device` needs only `df -h /` and a rerun of those steps, because no commit need be at fault (2026-12-24, 15de3ef1a).
7. Fact: none
