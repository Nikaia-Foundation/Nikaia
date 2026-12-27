Result: done
Tests: `nikaia run scripts/warnings.nika -- scripts/drive.nika` green (NK1350 0, census 5); `nikaia test --project tests/compiler --filter drive_` 56 passed, 0 failed; the full short checks were not rerun, the driver does that next
Gate: green
Deviation: applied the 9 lines of develop's `5532301481` to the lane as `244713b5af` (not pushed), although the cause lay in develop, because the driver merges develop only after green short checks; left the NK1350 census line at 5 to avoid a merge conflict in `docs/warnings.baseline`
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Pushed: local 244713b5af083087929c6aec580baf1db9ffc741
Commit: The driver lends what it only lent a copy of (the lines of 5532301481, for the lane's short checks)
Files: scripts/drive.nika

> The lane's short checks should pass now. They were red because `scripts/drive.nika` had 4 more NK1350 warnings (a `.clone()` made only to lend the copy) than the census allows.
> 
> **Cause:** all 4 came from `a24ab48bca`, "driver: a package that changes scripts and documents only is checked as such". It is a `develop` commit that reached the lane through the merge `eb8f6f8d53`, not one of the lane's own commits.
> 
> **Fix:** `develop` had already fixed this in `5532301481`, "The driver lends what it only lent a copy of". I applied its 9 lines to the lane unchanged and committed them as `244713b5af`, not pushed. The driver only merges `develop` once the short checks are green, so the lane couldn't have picked up the fix that way. Because the lines are identical on both sides, the later merge shouldn't conflict on them.
> 
> **Checks:**
> * The warning count for `scripts/drive.nika` is green, with 0 NK1350 against a census of 5.
> * All 56 `drive_` tests pass.
> * The pre-push steps that ran are green; it skipped the others. I didn't rerun the rest of the short checks, which the driver does next.
> 
> **Left as is:** I didn't lower the NK1350 line in `docs/warnings.baseline` from 5. `develop` changed the line next to it, so editing it here would cause a merge conflict. It can be lowered after the merge.
