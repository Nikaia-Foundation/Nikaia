1. **Most turns or time:** nothing. The dependency check showed the block in the first call: #4167 is open in the prompt's state list, and `git log` finds no `Fixes #4167`.
2. **Looked up:** nothing besides the brief itself.
3. **Checks run:** reading the brief and `git log -400 --grep='Fixes #4167'`. Neither was wasted. I ran no probe, since an open dependency ends the run before it.
4. **One change that would have saved the most:** the driver should not hand a builder an issue whose own comments still say it "waits for #N" while #N is open. The 2026-12-20 driver comment says #2732 would not be queued, yet it was. A queue-time check of the prompt's *State of the issues* list against the `waits for` lines would have spared this run.
5. **What the issue lacked:**
   - `wrong I5`: the 2026-12-20 state paragraph implies #2732 can be built now (the ICE has been gone since the fix for #4210). But the dependency on #4167 was never lifted, and #4167 is still open. The issue should say whether #4167 is still needed.
   - `rules-gap`: no rule makes a state rewrite of an issue restate or drop the dependencies its comments named.
6. `Fact: Core | An issue's top-of-body state paragraph does not cancel a "waits for #N" in its comments; check #N's state in the prompt before any probe.`
7. `Fact: none` (nothing measured; the brief named no topic section).
