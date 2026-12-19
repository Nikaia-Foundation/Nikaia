1. **Most turns or time:** very little. Confirming the probe already passes took one call, and finding the fixing commit took two greps of `git log` for "receiver" and "channel". The only real decision was whether the existing test from #3538 already pinned this shape. It did not: that test walks the receiver inside the task, while this issue walks it in `main` with a detached task sending.
2. **What I looked up:** the subject of the fixing commit, "A `for` over a channel receiver waits for each value" (the fix for #3538). The driver could have handed it over by matching the Found against recent `Fixes` commits that touch the same names.
3. **Checks run:** the probe with `$NIKAIA_OLD`, the ancestry of the binaries in `target/bins`, the new test under `--both-settings`, pre-push, and the commit dry run. None was wasted. The ancestry check found no kept binary from before the fix, so no fails-before run was possible.
4. **Change that would save the most:** when a ready-made test that pins the shape could close an issue, the driver should first run the Found's probe on the tip binary. If it passes, the brief should say so up front and narrow the work to "write the pin test".
5. **What the issue lacked:**
   - `rules-gap`: no rule asks the driver to recheck a Found on the current tip before filing or queuing it. #3538's fix landed after the run that wrote this Found, so the issue arrived already fixed.
   - `knowledge: Core | When no kept binary under target/bins predates the fixing commit, an already-fixed issue's fails-before evidence is the Found's own recorded output.`
6. **Traps:**
   - `Fact: Core | A report's Body: that names another issue's fix must write "the fix for #N", not "Fixes #N", because commit.nika copies Body: into the message, where the word closes issues.`
   - `Fact: Probes | Before pinning an already-fixed probe, read the fixing commit's own test: it often covers a neighbouring shape (receiver walked in a task, not in main), and only the missing shape needs a new test.`
7. **Work area:** `Fact: none`. My brief named no topic section and I measured nothing.
