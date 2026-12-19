1. **Most cost:** almost nothing. The prompt's *State of the issues named above* list showed #4109, #4110, #4111 and #4114 still open. So I read the brief, found where the report goes, wrote it and ended after two tool calls.
2. **Looked up:** only the report path and its fields, which are in the brief. I needed no ADRs, language rules or file locations.
3. **Checks:** none. Following builder.md I skipped the probe, the build and the tests because a dependency was open, so nothing was wasted.
4. **One change:** the driver could check `Needs #N` against the open issues before it starts a builder at all. The run then would not happen. This is the same waste #1819 names (#1628 ran twice while it waited for open issues).
5. **What the issue lacked:** `rules-gap`: no rule asks the issue to keep its dependencies in the body. The *Needs* lines arrived only as comments, so the body's *To build* still reads as ready.
6. Fact: none
7. Fact: none
