Result: done
Tests: `nikaia test --project tests/compiler --filter drive_merge_check` passed (1 passed, 0 failed) after the fix; the driver's input showed it as the only failure (501 passed, 1 failed).
Gate: green
Deviation: I did not run `--both-settings` or repeat the run on the unfixed compiler; only the test's expected output changed, and the driver's log already showed it failing before the change.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Fact: Scripts | A change to what `scripts/drive.nika` logs must be checked against `tests/compiler/tests/drive_merge_check.stdout` in every lane, because a lane can hold test sections `develop` lacks (2026-12-27, 3b5bc58579).
