1. **Most cost:** the run was short. The bulkiest reading was `qa-input.txt`, about 70 KB of passing-test lines and commit list, to find two red steps.
2. **Looked up:** the replacement for `ADR-touch-kinds-v1` (v2, D5 unchanged), in `docs/history/adr/README.md`, and how `pre_push_staged_only` builds its temporary repository. The checker's message already points to the README, so neither was costly.
3. **Checks:** I ran `pre_push_staged_only` before and after the commit, a commit dry run, `pre-push.nika`, and `check-adr-refs`. The first test run was red as expected for an uncommitted fix, but it showed that `adr-refs` was its only red step. No build or clippy was needed for a docs-only change.
4. **One change:** have the driver put only the red steps and their failing output at the top of `qa-input.txt`, leaving out the `... ok` lines.
5. **Lacked:**
   - `knowledge: Scripts | pre_push_staged_only runs pre-push on HEAD's tree, so an ADR citation that is red at HEAD fails it too, and it turns green only once the fix is committed.`
   - `rules-gap`: the input did not say that both red steps had one cause.
6. `Fact: Scripts | A merge that brings in a new ADR version can turn check-adr-refs red for an ADR the lane added earlier with the old name, so run nikaia run scripts/check-adr-refs.nika after merging develop.`
7. `Fact: none`

One thing I noticed and left out of the report: the `pre-push.nika` run printed a raw-sink diagnostic about `args` from `cli::args` (line 623, allowed by `raw-sinks = "warn"`). I did not check whether it is new or counted in the warnings census, since that step was skipped for a docs-only change.
