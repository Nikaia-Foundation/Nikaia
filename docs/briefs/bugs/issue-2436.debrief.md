1. **What cost the most:** almost nothing. The probe passed on the first run, and `git log -60 -- buffers.nika` found the fixing commit right away. The longest wait was `pre-push` plus the two `commit.nika` runs, each printing pages of raw-sinks warnings.
2. **What I looked up that the brief could have handed me:** only whether `target/bins` held a binary older than the fix. The issue named `buffers.nika made_here`, which pointed the history search straight at the fix.
3. **Checks run:** the probe in the issue's exact one-line form and laid out over lines (one would have done), the new test with `--both-settings`, `pre-push`, and the commit dry run. Wasted: the one-line form only repeated the laid-out run. The run that would have shown the test failing before the fix could not happen: no older binary was kept.
4. **One change that would save the most:** the driver should keep one binary per day for a week in `target/bins`, or builder.md should say how to show a test failing before the fix when the fix is already in. Today an "already fixed" issue can't do that step without a second `target/`.
5. **What the issue lacked:**
   - `rules-gap`: an issue the driver files from a run's `Found:` doesn't name the HEAD sha that run built on. With it, `git log <sha>..HEAD -- <traced file>` finds the fix in one step.
   - `knowledge: Probes | target/bins keeps only the latest few HEAD binaries, so the failing-before run of an already-fixed issue usually can't be done; say so under Tests: and name the dates of the fix and of the run that filed the issue instead.`
6. **Traps for the next builder:**
   - `Fact: Core | When target/fast/nikaia is only behind HEAD by unrelated commits, probe with $NIKAIA_OLD (HEAD's binary) instead of building; scripts/probe.nika always uses target/fast/nikaia.`
   - `Fact: Probes | For an issue whose Found names a traced file, git log -60 --oneline -- <that file> finds a fix that landed under another issue's number faster than grepping commit messages.`
7. **For the next builder in this area:** `Fact: none`. My brief named no topic section, and I measured nothing.
