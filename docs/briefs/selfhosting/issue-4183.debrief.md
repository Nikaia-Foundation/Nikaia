1. **Most cost:** almost nothing. The prompt showed #4182 as open, so the run ended after two tool calls: reading the brief and writing the report.
2. **Looked up:** nothing. The brief and the inlined state of the issues were enough to see it was blocked.
3. **Checks:** I ran none. I didn't run the issue's probe because the issue has none. No build, no tests, so nothing was wasted.
4. **One change:** the driver should check the prose "Built on #N" the same way it checks `Needs #N`. Its own comments show it caught the open #4182, yet the run started anyway (maybe because the label was set back to `ready`). That cost a whole run for nothing.
5. **What the issue lacked:**
   - `rules-gap`: the dependency is written as "Built on Nikaia in crates/nikaia (#4182)". That is not one of the dependency words the driver reads (`Needs`/`After`/`Blocked by`/...), so a run was started while #4182 was still open. It should read `Needs #4182`.
   - Correction to my report: I wrote `Issue: broke I13` without reading `docs/issues.md`. I13 is about commenting on the issue, not about naming dependencies, so that label is probably wrong. It should be the `rules-gap` above.
   - `broke I5`(?): the issue gives no probe to run first, which a block move should have, even if it is only `nikaia run tools/self-hosting.nika` as the baseline line count.
6. Fact: Core | An issue whose only dependency is in prose ("Built on #N") still gets queued; check the `#N` state under *State of the issues named above* before anything else.
7. Fact: none (no work was done in a topic section; I measured no figures).
