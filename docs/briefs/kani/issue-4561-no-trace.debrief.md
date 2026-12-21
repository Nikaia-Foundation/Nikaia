1. **Most cost:** almost nothing. It took four tool calls: reading the brief, checking `#4553` in `git log`, and writing and then correcting the report. The one slip was a `Fixes: none` line, which the rules forbid, and I had to delete it again.
2. **Looked up:** whether `#4553` was really still open. The prompt's state list already said so. I only confirmed that `develop` has a "Part of #4553" commit and no `Fixes #4553`.
3. **Checks:** `git log --grep='4553'` and `git log --format=%B` on that commit, then the disk figures (`du`, `df`). None was wasted, but the `git log` was strictly redundant given the prompt's state list.
4. **Change that would save the most:** the driver should not hand out an issue whose `Needs #N` is still open. The brief could also print "dependency #4553 open → blocked" at the top.
5. **What the issue lacked:**
   - `rules-gap`: the issue was queued as `ready` although "Needs #4553" was still open. No rule in `docs/issues.md` makes the status label follow open `Needs`. A `blocked` label would have kept it from being queued.
   - `knowledge: Core | A "Part of #N" commit on develop does not mean #N is done; a dependency counts as closed only by its state or a "Fixes #N" commit.`
6. Fact: Core | The report template's `Fixes:` field takes no `none`: leave the line out when nothing was committed, or `commit.nika` writes "Fixes none" into the message.
7. Fact: none (I measured nothing in the Kani area; the only figures are the cache, 1.7G, and the disk, 7.8G free, on 2026-12-21 at develop HEAD).
