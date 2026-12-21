1. **What cost the most:** nothing much. Reading the brief and writing the report took four calls. The dependency check settled the run before any edit or probe.
2. **What I looked up:** nothing. The prompt held the issue, its comments and the state of #4558.
3. **Checks run:** only the dependency check. #4558 is open, so the run was blocked. No probe, no build, no tests, so nothing was wasted.
4. **One change that would have saved the most:** the driver should not hand out an issue whose own comment says it waits for an open issue. Its comment on #4553 says it is "not queued", yet the brief was written and a builder started. A gate before the brief is written, reading the issue's comments for `waits for #N`, would have saved this whole run.
5. **What the issue lacked:**
   - `rules-gap`: the issue body does not name `Needs #4558`; only the driver's comment does. A rule should ask an issue that gets a dependency later to have it added to its body.
   - `rules-gap`: no rule stops a brief from being written for an issue that the driver's own comment marks as not queued.
6. **Trap for the next builder:**
   - `Fact: Core | Read an inlined issue's comments before anything else: a driver comment "waits for #N, still open" can stand where the body has no Needs line, and it ends the run as blocked.`
7. **Work area:** none. My brief named no topic section and I did not work in one.
   - `Fact: none`
