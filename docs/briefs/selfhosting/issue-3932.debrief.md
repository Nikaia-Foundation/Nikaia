1. **Most cost:** almost nothing. Reading the brief and the issue state in the prompt was enough: #4109, #4110, #4111 and #4114 were still open, so the run ended after two tool calls.
2. **Looked up:** nothing. The prompt listed the state of every issue named, so I needed neither `git log --grep` nor any ADR.
3. **Checks:** none run, and none wasted. The issue has no probe to run, and I built and tested nothing because the dependencies were open.
4. **One change:** the driver should not queue an issue whose `Needs #N` lines are still open. The state list in the prompt already shows four open ones, so this run and its tokens were spent for nothing.
5. **What the issue lacked:**
   - `rules-gap`: the issue carries `Needs #4109/#4110/#4111/#4114` but was handed out as work. A rule should require the `blocked` label while any `Needs #N` is open.
   - `rules-gap`: To build item 1 (the frame, plus `ascii`/`span` moving in from #3933) seems not to need the open trait issues. Under the current rule, though, any open dependency blocks the whole issue. Splitting the frame into its own issue would let it go ahead now. My report said `Issue: complete`; these two points belong there instead.
6. `Fact: Core | An issue whose comments hold "Needs #N" lines can be queued while those issues are open; check the prompt's state list first, and with any of them open, end the run as blocked before reading anything else.`
7. `Fact: none`
