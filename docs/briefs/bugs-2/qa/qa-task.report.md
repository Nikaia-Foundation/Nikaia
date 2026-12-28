Result: done
Tests: `nikaia test --project tests/compiler --filter drive_package` with the `83f1a400b4` binary: 2 passed, 0 failed, and no tracked file changed afterwards
Gate: green
Deviation: the whole short check was not rerun, and nothing was committed because `068d00e7a1` had already fixed the cause
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the QA input was for a check of `bdb7ddb1` whose cause had already been fixed on `HEAD` by `068d00e7a1`
Pushed: none

> The red check is already fixed at `HEAD` (`83f1a400b4`), so I committed nothing.
> 
> **Cause:** the merge `b80278e1ce` combined changes to `tests/compiler/src` from both sides but kept only one side's hash for `src/main.nika` in `tests/compiler/nikaia.lock`. Every test run then rewrote the file, so the check on `bdb7ddb1` ended red with `files-changed-by-the-check`, although no step had failed.
> 
> **Fix:** `068d00e7a1`, "tests/compiler: the lock names the sources two merged branches left", was committed after that check ran.
> 
> **Checked:** I ran `nikaia test --project tests/compiler --filter drive_package` with the binary built for `83f1a400b4`. Both tests passed and no tracked file changed, so the lock is no longer rewritten. I did not rerun the whole short check; the driver does that after this.
