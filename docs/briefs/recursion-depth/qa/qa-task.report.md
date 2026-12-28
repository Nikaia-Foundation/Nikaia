Result: partial, the red is explained as outdated (it was on merge `38d2ced0`, and `HEAD` `45820a5b99` already holds the missing ledger line), but why the merge step's ledger rebuild dropped that line is still unknown
Tests: in a scratch copy of `HEAD`, `nikaia build` in `packages/logic` exited 0, `nikaia build` in `packages/logic-sound` exited 0 and `nikaia test` there gave 18 passed, 0 failed; the trace line stayed each time and nothing under `packages/logic` changed; the `solver_` and `prover_` tests and the full check were not run
Gate: green
Deviation: committed nothing, since `HEAD` needed no fix; the green gate is the one `drive.log` records for `45820a5b`, not one I ran
Found: the ledger rebuilt by the merge step and the check on the same merge disagree about `packages/logic/nikaia.proofs`; `38d2ced0` lacks a line that both its parents hold, and the check ended `files-changed-by-the-check M packages/logic/nikaia.proofs` after adding `+trace fg+l4daSqItBnPp*G`m`0PtXy-a`WV7tk:h:LZ8A`
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the input gave a result for a merge that a later green run had already replaced, so I had to establish from `drive.log` and git history that it was outdated
Pushed: none

> I committed nothing: the red check was on an older merge, and I found nothing to fix at today's `HEAD`.
> 
> **What was red.** The check ran on merge `38d2ced0` and failed only because one of its own steps changed a tracked file. It added this one line to `packages/logic/nikaia.proofs`:
> 
> ```
> +trace fg+l4daSqItBnPp*G`m`0PtXy-a`WV7tk:h:LZ8A
> ```
> 
> **Why it no longer applies.**
> - `HEAD` (`45820a5b99`) already has that line, and it contains the current `origin/develop`, so merging the two changes nothing.
> - According to `drive.log`, the short checks on `45820a5b` were green and the commit was pushed and queued for integration. The log prints the red result for `38d2ced0` after that, so it arrived late.
> - The working tree is clean after those checks.
> 
> **What I checked.** In a scratch copy of `HEAD`, I ran `nikaia build` in `packages/logic`, then `nikaia build` and `nikaia test` in `packages/logic-sound` (18 passed). The line stayed each time and nothing under `packages/logic` changed. I did not run the `solver_` and `prover_` tests or repeat the whole check.
> 
> **Still unexplained, and it could turn a later check red.** The line was in both parents of `38d2ced0` (`59bd7e9a03` and `7281d784f6`) and in their merge base, but not in the merge commit. The ledger the merge step rebuilt at 11:21 in `target/check-tree/target/ledger-tree` doesn't have it either. A later step of the same check then wrote it back. So rebuilding the ledgers and running the checks disagreed about whether this proof entry is needed. I did not find which step writes it, or why the rebuild dropped it.
> 
> I left the driver's `target/check-tree` as it was, including its modified `nikaia.proofs`.
