1. **Most time:** running the driver tests, then redoing the edit after `nikaia fmt` rewrote about 2600 lines of `scripts/drive.nika` and reformatted the test.
2. **Lookups:** how the short checks start clippy, that `drive_check_builds` (#5079) capped only the check for the mark, and that `drive_merge_check` drives the short-check steps with a stub `cargo`.
3. **Checks:** clippy alone, `drive_merge_check` with and without the fix, four neighbouring driver tests, warnings and pre-push were all useful; the `nikaia fmt` run was wasted.
4. **One change:** have the QA input include the kernel's OOM lines (`dmesg`) whenever a failed step shows `signal: 9`.
5. **What the input lacked:** `rules-gap`: it did not say the clippy step was killed for memory rather than failing on a lint; that sat at the end of one very long log line.
6. Fact: Core | A short-check step ending in `signal: 9, SIGKILL` is usually the 14 GB cgroup limit: confirm with `dmesg | grep 'Memory cgroup out'` and rerun the step alone before suspecting a commit (2026-12-26, c8128b3f).
6. Fact: Scripts | `scripts/drive.nika` is not in `nikaia fmt` form at HEAD (about 2600 changed lines), so do not run `fmt` on it (2026-12-26, c8128b3f).
6. Fact: Scripts | `tests/compiler/tests/drive_merge_check.nika` runs the driver's local check steps against a stub `cargo` and compiler, so a change to how a step is started is tested there.
7. Fact: CI and caches | `cargo clippy --all-targets -- -D warnings` run alone took 1:26 and passed, against 966 s until the kill beside the other short checks (2026-12-26, c8128b3f; fix in fa256621).
