1. **What cost the most:** almost nothing. Reading the brief and the inlined state list showed that #4274 is open. The run took three tool calls.
2. **What I looked up:** nothing. The prompt held the dependency's state and the earlier ADR commit (D7).
3. **Checks:** I read the brief and listed the `#4274` commits with `git log --grep`. I checked the disk at the end. None of these were wasted. I did not run the issue's probe or confirm that NK2730/NK2731 already exist in `check_core_method.nika`, because the open dependency ends the run first.
4. **One change that would have saved the most:** the driver should not queue an issue whose `Depends on #N` is still open. The check needs only the state list the driver already writes, so a builder run would not be spent on finding it.
5. **What the issue lacked:**
   - **rules-gap:** the dependency on #4274 is only that `process::command` must exist. Many `Part of #4274` commits on develop (D3, D4, D6, the NK2732 removal) suggest that part may already have landed. If so, the issue could have named the exact part of #4274 it needs, or a commit, so a run can tell a real block from an umbrella issue still open for other work. Nothing in `docs/issues.md` asks a `Depends on` line to say which part of the dependency is needed.
   - Otherwise the issue holds what the rules ask for: a probe, the file, the code block, a *Done when* and the ADR D7.
6. Fact: Core | An issue that says `Depends on #N` with #N open ends the run as blocked even when the needed part of #N has landed, so check `git log -400 --grep='#N'` only to fill `Found:`, not to override the rule.
7. Fact: none
   - I worked in no topic section and measured no figures.
