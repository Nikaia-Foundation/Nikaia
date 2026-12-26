1. **Cost:** the two `warnings.nika` runs, about 5 minutes each. My `tail` filter cut off the verdict line of the first, so I had to run it again.
2. **Looked up:** that the warned line differed between the merged commit and HEAD. `git blame` and `merge-base` showed that `develop` had introduced it (99c10b33b3) and already removed it (7539dea30f). The input could have said both.
3. **Checks:** one `warnings.nika` run with its exit code and first line was enough, so the first run was wasted. I ran no build or tests, as nothing changed.
4. **Best single change:** when the merge check is red, the driver should check whether current `origin/develop` has already changed the named lines. If it has, it should merge and recheck before starting QA.
5. **What the work order lacked:**
   - `rules-gap`: the input did not say which parent of the merge brought in the warning.
   - `rules-gap`: the task gives no result for a cause in `develop` alone that is already fixed there. It asks for `blocked` with `Found:`, which would have filed an issue for a defect that no longer exists.
6. **Traps:**
   - `Fact: Scripts | warnings.nika prints its verdict ("warnings green/red: ...") as the first line and can list many below-census counts after it, so read the exit code and head of a saved log, never the tail (qa-task, d1b9554313).`
   - `Fact: Core | A merge-check red on an older merge commit may already be fixed at HEAD: compare the named line with git show <merge>:FILE before repairing (qa-task, 8477e53b vs d1b9554313).`
7. `Fact: none`
