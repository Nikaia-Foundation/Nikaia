**(1) Cost:** waiting on the standalone `-j 1` clippy run (176 s), then the `drive_` tests. Most reading went into `scripts/drive.nika`, to find where the round starts clippy and which test stubs it.

**(2) Looked up:** `drive_check_builds` (the #5079 limit), the round's clippy step in `drive_watch_tests`, the `dmesg` OOM lines, and `drive_package.nika` as the test that records the stubbed cargo calls.

**(3) Checks:** clippy `-j 1`, `drive_package` with and without the fix, the `drive_` filter (55 passed) and pre-push. `warnings.nika` changed nothing; none of the others was wasted.

**(4) One change:** have the QA template say that a `SIGKILL` step is memory: confirm it with `dmesg`, then rerun that step alone with `-j 1`.

**(5) Missing from the brief:**
- `rules-gap`: the QA template does not say what to do when a red step comes from the environment and no batch commit caused it.
- `knowledge: Core | A check ending in "signal: 9, SIGKILL" was ended by the memory cgroup's OOM killer (confirm in dmesg), not by a lint.`

**(6) Traps:**
Fact: Core | `tests/compiler/tests/drive_package.nika` runs the driver's whole round against stub `cargo` and compiler and logs each call in `bin/ran`, so a change to a round's command is testable there.

**(7) Work area:**
Fact: CI and caches | On 2026-12-26, `cargo clippy -j 1 -q --all-targets -- -D warnings` passed alone in 176 s on d8e58f1d, after the short checks' unlimited clippy was OOM-killed (clippy-driver at about 4.4 GB, 16 GB machine).
Fact: CI and caches | Since d10da650 (2026-12-26), the round's clippy in `drive_watch_tests` (`scripts/drive.nika`) takes `-j` from `drive_check_builds`, one compile per 8 GB.
