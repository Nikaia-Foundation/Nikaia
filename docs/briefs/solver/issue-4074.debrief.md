1. **Most turns or time:** almost nothing. The block showed in the first two turns: the comment that splits the issue into parts, plus a `git log` check that none of the parts has a commit yet.
2. **Looked up:** nothing. The prompt already held the state of every part (#4434–#4440).
3. **Checks run:** reading the brief, `git log -400 --grep` for each part, and the disk figures. None was wasted. I ran no probe, because the issue has none and the work had not started.
4. **Change that would save the most:** the driver should not queue an issue whose comments split it into open parts, or `agent.nika` should flag "split into #N…" in the brief header. The run would then never start.
5. **What the issue lacked:**
   - `broke I9`: after the split, the umbrella issue still carries `ready`, though it should be `blocked` or `note` until its parts close.
   - `rules-gap`: no rule says that an issue whose items moved into child issues takes `Needs:` on those children. A plain `Needs #4434 … #4440` line in the body would have let the dependency check catch it.
6. Fact: Core | An issue whose comment splits its *To build* into new issues is an umbrella: report `Result: blocked`, with the open parts under `Needs:`, before reading any code.
7. Fact: none
