1. **Cost:** almost nothing. I used three tool calls: I read the brief, ran one `git log` for #4441, and wrote the report. The prompt already gave #4441's state as open, so the run ended before any edit.
2. **Looked up:** nothing. The state list and the driver's comment ("waits for #4441") settled the dependency.
3. **Checks:** one `git log -400 --all --grep='#4441'`. It found "solver-research.md: where the SAT core's memory and instructions go…", with no `Fixes #4441`. That confirmed the state, but the prompt had already said #4441 was open, so the check was close to wasted.
4. **One change:** the driver should not start a builder at all while its own comment says the issue waits for an open issue (here #4441). A run that only reports blocked costs a start for nothing (#1819). Gating the queue on that comment would have saved this whole run.
5. **Issue judged:** complete. It names its dependency in its first lines ("Builds on the baseline of #4441"), and the comment repeats it. One weak spot: "Builds on" is not one of the dependency phrases the builder rules list ("Needs #N", "After #N", "Blocked by #N", "waits for #N", "Depends on #N"), so only the driver's comment made the dependency plain.
   rules-gap: an issue's dependency wording ("Builds on #N") is not on the driver's list of phrases; issues should write "Needs #N".
6. Fact: Core | A dependency's commit can be on a queue branch (`git log --all` finds one for #4441 on `queue/sat-core`) while the issue stays open; only a closed issue or a `Fixes #N` counts.
7. Fact: none (this run measured nothing).
