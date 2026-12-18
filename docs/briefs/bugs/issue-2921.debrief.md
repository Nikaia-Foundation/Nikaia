1. **Most time:** two `lower-std` fixpoint tries, both stopped at the background limit (20 min tree-wide, then 60 min `lower_mine.nika`). About 80 minutes of wall time went there with nothing written. Before that, about 10 turns went to "already fixed on develop": `target/fast/nikaia` had been built from an uncommitted draft for this very issue, and only `git blame` showing "Not Committed Yet" gave that away.
2. **Looked up:** that the tree held a draft of this issue (the brief and prompt never said so), which earlier binary in `target/bins` predates the draft (needed for the fails-before run), and how `commit.nika` treats an unchanged `lowered.rs`.
3. **Checks run:** probes (useful), the draft's two tests under `--both-settings`, the fails-before run on `target/bins/dab5a13a73fc`, the `open_number`/`overflow`/`fit` filters, fmt on scratch copies, pre-push and the dry-run. Wasted: both `lower-std` runs, and the `git log -S` searches for a "fixing commit" that did not exist.
4. **One change:** the driver should tell a run when it applies an earlier run's draft to the tree ("the tree holds the draft of run X: files…"), and warn that `$NIKAIA_OLD`/`target/fast` were built from it.
5. **Issue judged:**
   - `knowledge: Core | A binary built from a dirty tree makes the issue's probe pass even though develop still fails; check git status for the issue's own test names before you call it fixed.`
   - `wrong I7`: no. The cause the issue suspected (no operand-literal check exists; `met` literals are not measured) held.
   - Otherwise complete.
6. Traps for the next builder:
   - `Fact: Core | When git status shows the issue's own tests untracked, the tree is an earlier run's draft and $NIKAIA_OLD may have been built from it; take a pre-draft binary from target/bins (by mtime) for the fails-before run.`
   - `Fact: Lowering and lower-std | When lowered.rs is unchanged in the tree, commit.nika refuses it under Files: and needs a staged digest hunk under Partial:; stage HEAD's copy with the digest pre-push printed, using git apply --cached.`
   - `Fact: Lowering and lower-std | With another agent's bounds_*.nika uncommitted, even lower_mine.nika re-proves on one thread and passes the 60-minute background limit (2026-12-03, 0f3e4b6d2), so leave the fixpoint to the gate and say so under Tests:.`
7. `Fact: none`
