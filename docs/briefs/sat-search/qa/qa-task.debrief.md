1. **Most time:** waiting on checks (clippy alone 187 s, `drive_merge_check` 138 s, `drive_package` 63 s). The diagnosis itself was short: `dmesg` showed the memory kill.
2. **Looked up:** `drive_check_builds` (#5079) in `scripts/drive.nika` already solves this for the mark check, while the short checks' clippy step in `drive_suite` did not use it.
3. **Checks:** clippy alone, both driver tests, pre-push and `warnings.nika` were useful. The `cargo build` was a no-op (0.13 s), and `nikaia fmt` on `drive.nika` was wasted and had to be undone. The full round under load was not repeated, so the fix is not shown to stop the kill.
4. **Brief change:** `qa-task.md` should say that a step ending in `SIGKILL` with no `error[...]` is checked in `dmesg` for a cgroup memory kill before any commit is suspected.
5. **Issue:** `knowledge: Scripts | A short-checks step killed with signal 9 is usually the cgroup's memory limit (about 13.4 GiB here), which dmesg shows with each process's size.`
6. Traps:
   - `Fact: Scripts | nikaia fmt rewrites all of scripts/drive.nika (about 2600 changed lines at 7ea942b7), so do not run it there for a small fix.`
   - `Fact: Scripts | The running driver is a binary built from the old scripts/drive.nika, so a QA fix to it probably takes effect only after a driver restart (not checked).`
7. `Fact: CI and caches | 2026-12-26, 7ea942b7: clippy-driver on nikaia-compiler takes about 4.4 GB each for lib and lib test; cargo clippy -q --all-targets -- -D warnings run alone took 187 s (scripts/drive.nika, drive_suite and drive_check_builds).`
