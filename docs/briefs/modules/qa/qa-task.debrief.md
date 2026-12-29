Result: done
Tests: `nikaia test --std` with the `bc37221b12` compiler and sources gave 374 passed, 2 failed, three times; with the `a1c0d2d3c0` compiler on `HEAD` it gave 403 passed, 0 failed
Gate: green
Deviation: no commit, because the two failures were already fixed on the lane by `42a13e750f`; I did not run pre-push or the other short checks on `HEAD`
Found: `drive_check_turn` in `scripts/drive.nika` starts a repair for any red `check-result.txt` without asking whether `HEAD` has moved past the checked commit; `drive.log` shows `CHECK bc37221b red, no mark: nikaia test --std` after the restart, when `HEAD` already held the fix (whether this is intended is unchecked)
Needs: none
Changelog: none
Issue: rules-gap, the log tails in `qa-input.txt` and `check.log` did not name the two failing tests, only the count
Owner: none
Comment: none
Friction: finding the names of the two failing tests, which meant rebuilding the checked commit's tree and running its std tests again
Fact: Core | A red mark check can be older than `HEAD`: compare the commit in `check-result.txt` with `HEAD` first, and reproduce on `git archive <sha>` in an empty directory with `NIKAIA_SYSROOT` set to its `crates` and the compiler in `target/bins/<sha>/nikaia` (2026-12-29, `bc37221b12`).
