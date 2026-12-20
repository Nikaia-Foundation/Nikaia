1. **Most turns:** none to speak of. It took three tool calls: read the brief, look in `git log` for #4249's fix, then confirm the fix is only on `origin/queue/bv` and write the report.
2. **Looked up:** whether the fix for #4249 had landed anywhere. The prompt's state said "open", but `git log` showed a `Fixes #4249` commit in the local checkout. Without that, it looked as if the fix was done and only the label was stale.
3. **Checks:** `git log -400 --grep='#4249'` and `git branch -r --contains` were both needed. Fetching `origin/develop` was partly wasted: it only confirmed the fix is not there yet.
4. **One change:** the driver could leave a brief out of the batch while a `Needs #N` is still only on `queue/<lane>`. Failing that, the state line could read "open (fix on queue/bv, not yet on develop)", so the builder doesn't have to sort out why a fix commit exists for an open issue.
5. **Issue:** complete. The dependency is named correctly; the issue was only queued before its dependency reached `develop`.
6. Fact: Core | A `Needs #N` whose `Fixes #N` commit is in the local checkout but only on `origin/queue/<lane>` (not on `origin/develop`) is still open: `git branch -r --contains SHA` settles it, and the run stops blocked.
7. Fact: none
