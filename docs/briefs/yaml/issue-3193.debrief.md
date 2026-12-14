1. **Most cost:** almost nothing. It took three tool calls to see that item 1 was already on develop and that the issue's last comment hands the rest to #3243.
2. **Looked up:** the earlier commit's message and `benches/yaml/README.md`, to confirm that item 1 and its figures had landed. The comments inlined in my prompt already said this.
3. **Checks:** only `git show --stat` of the earlier commit, a grep of the README and the disk figures. None was wasted. No build, probe or test was needed.
4. **Change that would save the most:** the driver should not queue an issue whose own latest comment says another open issue finishes and closes it. It should mark it `blocked` on that issue (#3243) instead.
5. **What the issue lacked:**
   - `broke I13`: its label stayed `ready` after the comment moved the rest of *Done when* to #3243. It should carry `blocked`, with a `Blocked by #3243` line the driver can read.
   - `rules-gap`: no rule says that a handover comment ("closed by that one") must also edit the issue body, or its *Done when*, to point to the issue that takes over.
6. `Fact: Core | Before planning, read the issue's last comments: a "the rest goes on in #N" comment with #N open means the run is blocked on #N and builds nothing.`
7. `Fact: yaml | Plain on large over bytes counts 706.0 M inclusive (598.8 M without resolve) against saphyr's fetch_plain_scalar at 426 M, measured with callgrind after the byte-scan commit (2026-12-05); what is left is the per-scalar steps of PlainMore in packages/yaml/src/main.nika, tracked in #3243.`
