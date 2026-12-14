1. **Most cost:** finding which steps build into which target directory. `drive.nika` is 7,400 lines, and nothing in it builds `target/release`: the perf gate only uses `target/release/nikaia`. One test round went to a path slip: I wrote `target/ledger-target/incremental` where `target/ledger-target/fast/incremental` was meant.
2. **Looked up:** which caller owns each build (`drive_tree_exe`, `drive_ledgers_refresh_on`, perfgate in `drive_watch_tests`), where `fs::scratch` names its trees (`crates/nikaia-std/src/fs.rs`), and the existing `drive_cleanup` test. The issue could have named these functions.
3. **Checks:** `nikaia check`, a hand run in a scratch dir, `drive_cleanup`/`drive_actions`, 13 related `drive_*` tests (they caught the path slip, so not wasted), and `pre-push`. `fmt --check` on `drive.nika` was wasted: the file was already unformatted at HEAD.
4. **One change:** builder.md could say that any change to `drive.nika` logging runs every `drive_*` test whose `.stdout` holds driver log lines. Bare `drive_log` lines land in their stdout, outside a lane.
5. **The issue:**
   - `wrong I3`: the 10 % fallback keeps everything the first item builds, so the measurement decides nothing.
   - `broke I5`: *Done when* can only be seen on a live driver session.
   - `broke I2`: no function names given (`drive_ledgers_refresh_on`, `drive_watch_tests`).
   - `knowledge: Scripts | the driver never builds target/release itself; only the perf gate reads target/release/nikaia`.
6. Traps for the next builder:
   - Fact: Scripts | `drive_log` prints to stdout when the driver runs without a lane argument, so a new log line on a shared path shows in other `drive_*` tests' `.stdout`; log only when something happened.
   - Fact: Scripts | `scripts/drive.nika` is not in `nikaia fmt`'s style at HEAD, so `fmt --check` failing on it is not your change.
7. For the next builder in CI and caches:
   - Fact: CI and caches | the ledger tree's cargo cache lives in `target/ledger-target/fast/incremental` (not `target/ledger-target/incremental`); 2,222 MB on 2026-12-13 at 22236dfb4.
   - Fact: CI and caches | yaml-lane `MERGE timing` from the drive.*.log files to 2026-12-13: the first build step took a median of 286 s in 12 rounds right after an incremental cleanup, against 200 s in 35 other rounds (totals about 715-790 s).
