1. **What cost the most:** almost nothing; it was three tool calls. The one real cost was deciding which signal counts for #3960. The prompt lists it as open, while `git log --grep='Fixes #3960'` finds its fix in the local checkout.
2. **What I looked up:** only whether the step 1 commit had reached `origin/develop` (`git branch -r --contains`). The brief could have said that step 1 sits on `queue/generics` and has not been integrated yet.
3. **Checks run:** reading the brief, `git log --grep` for the fix, and `git branch -r --contains` for where it is. None were wasted. The git log check wasn't needed in the end, because #3960 is in the state list and that list decides.
4. **Change that would have saved the most:** the driver should not queue an issue whose `After #N` dependency is still open, even when its fix is waiting on the lane's own queue ref. Alternatively, builder.md could say that a fix on `queue/<lane>` counts as present for a later step in the same lane. Either way, the run would not have started only to block.
5. **What the issue lacked:**
   - `rules-gap`: no rule says whether a dependency fixed on the lane's own unmerged queue counts as closed for the next step in the same lane, so the order of steps 1 and 2 leaves a run that can only block.
6. Fact: Core | A dependency whose `Fixes #N` commit is on `origin/queue/<lane>` but not on `origin/develop` is still open, and the run ends blocked with `Needs: #N`; `git branch -r --contains <sha>` shows where the fix is.
7. Fact: none (I did no work in Ledger and bounds proofs or Packages before the block).
