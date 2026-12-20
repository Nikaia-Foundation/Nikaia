1. **Most cost:** almost nothing. I read the brief, saw #4358 open, and wrote a blocked report in about 3 turns. One extra edit went to removing a `Fixes: none` line I had written against the rule.
2. **Looked up:** nothing. The prompt's *State of the issues* list showed #4358 open, and the driver comment named it as the dependency.
3. **Checks:** none ran. I did not run the issue's probe, since its `stored` comes from the open #4358. Nothing was wasted.
4. **Change that would have saved the most:** the driver should not hand out a brief whose own driver comment says "waits for #N" while #N is open. Its own rule (#1819) already says so, and starting this run cost tokens for nothing.
5. **What the issue lacked:**
   - `broke I?`: the dependency on #4358 is only in a driver comment, not in the body as `Needs #4358`. My report labelled this `broke I13` without checking `docs/issues.md`. That number is a guess the supervisor should check, not a confirmed rule.
   - Otherwise the issue looks complete for building once #4358 closes: probe, command, suspected cause marked `suspected`, and a Done-when with a blocked branch.
6. Fact: Core | A brief rule says never write `Fixes: none`; with nothing committed, leave out the `Fixes:` line rather than filling it with `none` as the other empty fields are.
7. Fact: none (I measured nothing in the Kani area this run).
