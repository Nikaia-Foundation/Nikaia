1. Nothing cost much. The run took three tool calls: reading the brief, one `git log --grep='#4040'`, and writing the report. The open dependency was in the prompt's issue list, so the run ended before any reading or building.
2. I looked nothing up. The prompt already held the dependency's state ("#4040: open").
3. I ran `git log -400 --grep='#4040'`. It wasn't needed, since the prompt already gave the state. It found one commit that names #4040 without `Fixes`, which confirmed the state.
4. The driver could refuse to start a builder while any issue under the inlined issue's `Needs #N` is open. The prompt already holds that state, so this run cost money and gave nothing. The change belongs in the driver, not in builder.md.
5. `complete`. The issue states its dependency plainly ("Needs #4040"), as the rules ask.
6. Fact: Core | A `git log --grep='#N'` hit that names #N without `Fixes #N` (for example the `package_plan.nika` commit for #4040) does not close #N; the prompt's state list decides.
7. Fact: none (I measured nothing and opened no file of the work area).
