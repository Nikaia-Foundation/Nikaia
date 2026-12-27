Result: done
Tests: `nikaia test --project tests/compiler --filter drive_` gave 57 passed, 0 failed; `scripts/warnings.nika -- scripts/drive.nika` is green; `pre-push.nika` on the staged file is green; no clippy, since no Rust changed; committed locally as 2a07316fcf, not pushed
Gate: green
Deviation: The nine lines were already fixed on `develop` by 5532301481, and I applied the same edit in the lane, because the lane's HEAD carried the red code and had not merged that commit; `docs/warnings.baseline` was not lowered, to avoid a merge conflict with `develop`
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: `check.log` and `check-result.txt` in the lane directory were left from an earlier red check (75215b6cc8, unproved), so I had to compare timestamps and `drive.log` to tell which check was red
Pushed: local 2a07316fcfe68b0e940350ad251a4da4902c572f
Commit: The driver lends what it only lent a copy of, in the lane too
Files: scripts/drive.nika

> The red warnings step is fixed and committed locally as `2a07316fcf`, not pushed.
> 
> **Cause:** `scripts/drive.nika` had nine `.clone()` calls that only lent a copy (NK1350), against five in the census. The four new ones came from `a24ab48bca` ("driver: a package that changes scripts and documents only is checked as such"). That commit is already on `develop`, so none of the lane's own commits caused it.
> 
> **Fix:** `develop` had already fixed this in `5532301481` ("The driver lends what it only lent a copy of"). The lane hadn't merged it yet, so I applied the same nine lines here, which should merge cleanly.
> 
> **Checked:**
> - The warnings step is green, with no NK1350 left in the file.
> - All 57 `drive_` tests pass.
> - `pre-push.nika` is green on the staged file. No Rust changed, so I didn't run clippy.
> 
> I didn't lower `docs/warnings.baseline`, although the file now counts below it (NK1350 0 of 5, NK1308 7 of 10). `develop` didn't lower it either, and leaving it alone avoids a merge conflict.
