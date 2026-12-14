1. **What cost the most:** almost nothing. Three tool calls: I read the brief, searched the git log for a `Fixes #2425` commit, fetched origin/develop and searched again, then wrote the report. The only open question was how to read the state of A mut parameter may receive views of another lent parameter, inferred (#2425): the prompt does not include that issue, so I fell back on the `git log -400 --grep='Fixes #N'` rule.
2. **What I looked up:** nothing from the ADRs or the language. The one missing fact was #2425's state, which the driver could have put in the prompt next to #2570, since #2570 names it as `After #2425`.
3. **Checks run:** `git log -400 --grep='Fixes #2425'` on HEAD and on origin/develop, plus `git log --grep='#2425'` to see the `Part of #2425` commits. None were wasted. I ran no probe: the dependency was open, so the run stopped before probing, as the rules say.
4. **Change that would save the most:** the driver should list the state of every issue named after `After`/`Needs`/`Blocked by` in the prompt, or not queue an issue whose `After #N` is still open. As it is, this run was spent only to find the block.
5. **What the issue lacked:**
   - `rules-gap`: #2570 depends on an open #2425 but was queued as ready. No rule in `docs/issues.md` stops a `ready` label on an issue whose `After #N` is still open.
   - Otherwise the issue is `complete` for its purpose: it has a *To build* list, a *Done when* and the places D14 names.
6. **Traps:**
   - Fact: Core | An issue that says `After #N` gets no state for #N in the prompt; it counts as closed only if `git log -400 --grep='Fixes #N'` finds the fix on HEAD or origin/develop. `Part of #N` commits do not close it.
7. Fact: none
