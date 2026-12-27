1. **Cost:** mostly waiting on the `drive_check_*` tests (mark 1m27, branch 2m53, turn 2m30 each on the old binary), run three times. Turns went to my own slips: `$S` was not kept between Bash calls, so scratch files landed in `/` and two background runs failed with 127. `nikaia fmt` also rewrote four files that I had to restore.
2. **Looked up:** whether `NIKAIA_EXE` reaches a script's children, where a compiler finds its sysroot, and that the tests symlinked an uncommitted `drive.nika`.
3. **Checks:** the changed test on the unfixed script (red), `drive_check_` and then all `drive_` tests (52 passed), `warnings.nika`, `pre-push.nika`. Wasted: the baseline run of three tests already green, and the two 127 runs.
4. **One change:** `builder.md` should say that shell variables do not last between Bash calls, so scripts need the absolute scratchpad path.
5. **Issue lacked:**
   - `rules-gap`: the three tests that start a check keep `scripts/drive.nika` as an ignored symlink, so reading it from `HEAD` breaks them until they commit a copy.
   - `knowledge: Scripts | std's process module removes NIKAIA_EXE and NIKAIA_MAIN from a child's environment, so the compiler that runs a script does not leak into its steps.`
6. **Traps:**
   - `Fact: Core | A shell variable such as $S is gone in the next Bash call, and "$S/x" then writes to /x: use the absolute scratchpad path.`
   - `Fact: Scripts | scripts/drive.nika and the drive_check_* tests are not in fmt's style (2026-12-25, d53989e178): do not run nikaia fmt on them in place, it rewrites the whole file.`
7. **Same area next:**
   - `Fact: Scripts | The check for the mark is drive_check_start, drive_check_copies, drive_check_suite and drive_check_run in scripts/drive.nika; its claim target/check-run holds the compiler and script it runs on (2026-12-25, 77eea678).`
   - `Fact: Scripts | nikaia test --filter drive_ in tests/compiler runs 52 tests, all green (2026-12-25, tree of 77eea678).`
   - `Fact: Scripts | The check's compiler copy still reads std from target/ledger-tree, which the lane's merges move, so its script could compile against a newer std; read from the code, not seen to fail (2026-12-25, 77eea678).`
