1. **What cost the most:** almost nothing. The blocker showed in the prompt itself: the issue says `After #906`, and the list of issue states shows #906 as open. I read the brief, wrote the report and ended in two tool calls.
2. **What I had to look up:** nothing. The brief and the prompt held everything the blocked check needs.
3. **Checks:** I ran none. The issue has no probe to run, and I didn't search `git log` for #906's fix because the prompt's state line counts as the answer. Nothing was wasted.
4. **One change that would save the most:** the driver could skip queuing an issue whose `After #N`/`Needs #N` points at an issue listed as open. That would spare a whole agent start and the reading of the brief.
5. **What the issue lacked:**
   - `broke I5`: the issue has no probe of the `comptime?` gap as it stands today. The blocked check had nothing to run, and the next builder will need one to start.
   - `rules-gap`: no rule stops an issue from being queued as `ready` while its `After #N` is still open. It should carry the `blocked` label until #906 closes.
6. `Fact: Core | An issue whose "After #N" or "Part of #N" names an issue listed as open under "State of the issues named above" is blocked at once: write the report with "Needs: #N" and run no probe or build.`
7. `Fact: none`. My brief named no topic section, and I did no work in one.
