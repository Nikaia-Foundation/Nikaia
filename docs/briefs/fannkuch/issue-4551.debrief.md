1. **What cost the most:** almost nothing. The run took three tool calls: I read the brief, saw from the driver's comment and the state list that #4570 is open, and wrote the report.
2. **What I looked up:** nothing. The prompt already had the dependency's state, which was all the decision needed.
3. **Checks:** none ran, and none were wasted. I skipped the issue's probe on purpose, because the blocked rule ends the run before it.
4. **Change that would save the most:** don't hand out the brief at all while a `Needs`/`waits for` dependency is open. The driver had already written "not queued, waits for #4570", but this run still started. The brief generator should check that comment, or the `blocked` label, before writing a brief.
5. **What the issue lacked:**
   - `rules-gap`: the dependency on #4570 appears only in a driver comment, never in the issue body as `Needs #4570`.
   - My report wrongly filed this as `broke I9`. I9 covers steps that need GitHub, not dependencies, and I didn't check which rule, if any, asks an issue to name its dependencies. The report's `Issue:` field should read `rules-gap` instead.
   - The issue doesn't say what #4570 is or why this one waits for it, so a later builder can't judge whether the wait is still needed.
6. `Fact: Core | A driver comment "not queued, this issue waits for #N" counts as a dependency even when the issue body names none, so check its #N in the state list first.`
7. `Fact: none` (I measured nothing in the fannkuch/simd area).
