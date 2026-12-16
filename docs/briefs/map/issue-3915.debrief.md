1. **Most cost:** almost nothing. The run took two tool calls: reading the brief, then writing the report. The dependency check came straight from the prompt's issue state list, so I didn't run a probe or build anything.
2. **Looked up:** nothing. One correction: I didn't read `docs/issues.md`, so the rule number in my report's `Issue:` line (`broke I4`) was a guess. The supervisor should check which rule covers dependency lines before filing it.
3. **Checks:** I ran none. Because the run was blocked, `git log --grep` and the issue's probe weren't needed: the state list says #3912 is open.
4. **One change:** the driver shouldn't queue an issue whose comments still say "waits for #N" while #N is open. Doing so cost a whole agent start for nothing.
5. **Issue:**
   - `broke I?`: the body has no `Needs #3912` line; only the driver's comments name the wait. The rule number is unchecked.
   - `broke I?`: *Done when* needs #3920's branch weights, but the issue has no `Needs #3920` line.
   - `rules-gap`: the owner's comment handing the issue to the map lane doesn't say whether the wait for #3912 still holds.
6. `Fact: Core | An owner comment that moves an issue to another lane doesn't lift a driver "waits for #N" comment; check that #N is open in the prompt's state list and stop.`
7. `Fact: none` (I didn't measure anything in the map area).
