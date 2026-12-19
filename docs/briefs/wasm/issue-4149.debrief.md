1. **Most cost:** almost nothing. The prompt's issue-state block showed #4146, #4147 and #4148 open. One `git log --grep` and one `git branch -r --contains` showed their fixes sit only on `origin/queue/wasm`. That took 5 turns in total.
2. **Looked up:** whether the dependencies' `Fixes` commits had reached `develop`. The state block says "open" but not why. One line saying "fixed on `queue/wasm`, not yet on `develop`" would have settled it without the git checks.
3. **Checks:** `git log -400 --grep` (useful) and `branch -r --contains` (useful: it showed the fixes are only on the queue). No probe, build or test was run, and none was needed.
4. **Change that would save the most:** the driver should not start an issue whose `Needs #N` are still open, even when their fixes sit in a lane queue. Or it should hold the issue until the red lane has merged the queue onto `develop`.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue whose label is `blocked` to say whether its dependencies' fixes are already queued. The run started anyway, with the label still `blocked`.
   - Otherwise the issue is complete for a blocked check: its `Needs` lines are explicit.
6. `Fact: Core | A dependency whose "Fixes #N" commit is on origin/queue/<lane> but not on develop is still open (the issue closes only when the red lane merges the queue), so the run is blocked; check with git branch -r --contains <sha>.`
7. `Fact: CI and caches | On 2026-12-19, the fixes for wasm std (#4146), wasm panic (#4147) and wasm entry points (#4148) were on origin/queue/wasm (commits bbcad31a5, 39fd8a54c, 4b78efcd1) but not on develop; #4149 can start once they are merged.`
