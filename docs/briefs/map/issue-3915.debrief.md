1. **Cost:** almost nothing; the run took three tool calls. The only real decision was whether the fix commit for #3912 already counted as closing it. It was only on `origin/queue/map`, not on `develop`, and the prompt lists #3912 as open.
2. **Looked up:** the first run's report (`run1.report.md`) and `git log --grep='Fixes #3912'`. The brief could have said that #3912's fix is waiting on `queue/map` to reach `develop`.
3. **Checks:** reading the brief, the run1 report and the commit's branches were all needed. None was wasted, and no build or probe ran.
4. **Change:** the driver should not queue an issue whose own comments say it "waits for #N" while #N is open. That would have saved the whole run. This is the second such run.
5. **Issue judgement:**
   - `broke I6`: only the driver comments name #3912; the body should say "Needs #3912".
   - `rules-gap`: *Done when* asks for the weights of #3920 (still open) but does not say whether #3920 is also a dependency.
6. **Fact:** Core | A dependency whose `Fixes #N` commit sits only on `origin/queue/<lane>` is still open: the prompt's state list decides, and `git log --grep` on the local checkout can find a fix that is not on `develop`.
7. **Fact:** none (I measured nothing in the map area).
