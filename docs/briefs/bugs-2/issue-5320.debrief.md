1. **Most turns or time:** the runs of the driver tests, above all the last one with all 52 `drive_` tests. After that, one wasted edit round: `nikaia fmt` rewrote `scripts/drive.nika` and both tests whole, so I restored them and applied my hunks again.
2. **Looked up:** how `drive_resume`, `drive_backup` and `drive_check_turn` work together, and which tests cover them (`drive_backup`, `drive_check_turn`). The issue named the functions but not the tests.
3. **Checks:**
   - Useful: `drive_backup` and `drive_check_turn` against the old and the fixed script, `warnings.nika` (it caught four needless `.clone()`), all `drive_` tests, and pre-push.
   - Wasted: `nikaia check scripts/drive.nika`, whose output was only existing warnings, and the whole-file `fmt`.
4. **One change:** `builder.md` tells the builder to `nikaia fmt` a new test and every changed `.nika` of a draft. It should say to format a scratch copy first, and to keep only your own hunks where the file was not formatted before.
5. **Issue:** `complete`. The traced cause was right, and the suspected `green` case proved real. `red` was not run through a full turn; it goes through the same restore.
6. **Traps:**
   - Fact: Scripts | `scripts/drive.nika`, `drive_backup.nika` and `drive_check_turn.nika` are not in `fmt`'s style (2026-12-25, d53989e1), so `nikaia fmt` rewrites them whole; format a scratch copy and take over only your own hunks.
   - Fact: Scripts | To run a driver test against the unfixed script, unpack `git archive HEAD` into the scratchpad and copy the new test files in, because the test finds `scripts/drive.nika` from its own path and a running driver restarts when the checkout's copy changes.
7. **Same work area:**
   - Fact: Scripts | A driver's resume restores no lane file when `target/drive-backup.<lane>.last` holds the tree of the backup branch's tip, since that backup is this checkout's own (d53989e1, 2026-12-25).
   - Fact: Scripts | `drive_check_turn.nika` is the bench for the check's states (stub `cargo`, `gh`, compiler and agent), and its `kept` helper runs `--backup` or `--resume` between turns; run it with `nikaia test --filter drive_check_turn` in `tests/compiler`.
