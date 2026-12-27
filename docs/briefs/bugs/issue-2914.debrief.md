1. **Most cost:** almost nothing. The brief, the probe, a look at HEAD's commit and one filtered test made five tool calls. The issue was fixed by the commit just before this run.
2. **Looked up:** nothing beyond the HEAD commit's message and file list. They named the fix (#2913) and the test that pins it.
3. **Checks:** the probe with the issue's snippet, my own extended probe with a `for … join`, and `nikaia test --filter` on the existing test. The extended probe was half wasted: it added a join over a lent handle, which is NK2106 by design (ADR-async-v7 D40), and that only distracted from the push itself.
4. **Change:** have the driver re-run each `Found:` probe on the new HEAD before it queues the issue. The driver already pushes the fix commit, so #2914 could have been closed without starting an agent at all.
5. **What the issue lacked:**
   - `rules-gap: an issue filed from a Found does not say which issue its sibling Found from the same run became (#2913 here); a cross-link would have shown at once that the fix for #2913 also covered this.`
6. `Fact: Probes | An issue filed from a run's Found may be fixed by a sibling issue filed from the same run, so read `git log -5` on HEAD for the same topic before probing.`
7. `Fact: none`
