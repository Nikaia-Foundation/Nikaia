1. **Most time:** #5037's 38 uncommitted files overlapped the red lines. I made the fix in a second worktree (`check --unproved-checks=error` 3 min, then the ratchet and `lower-std`), then #5037's commit made it redundant, and the run was cut off while building there.
2. **Look-ups:** who owned the uncommitted files (stash, reflog, `drive.log`), and whether `qa-input.txt` still described HEAD.
3. **Checks:** the final `unproved.nika --check` on HEAD settled it. The worktree's `check`, ratchet run, `lower-std` and cut-off build were wasted in hindsight.
4. **One change:** the driver should not start QA on a checkout with uncommitted tracked files; it should first resume their builder, or name the files and their owner in the input.
5. **Lacked:**
   - `rules-gap`: `qa-input.txt` did not say that the checkout held an unfinished builder's work.
   - `rules-gap`: no rule tells QA what to do when that work covers the red lines.
6. **Traps:**
   - `Fact: Every run | Before fixing a red step from qa-input.txt, run that step on the current HEAD with the newest target/bins/<sha>/nikaia, since another builder's commit may already have fixed it.`
   - `Fact: Shared checkout | Where another agent's uncommitted edits cover your lines, a fix can be prepared in a scratch worktree and staged with git apply --cached, but check git log first because its owner may commit meanwhile.`
7. `Fact: none`
