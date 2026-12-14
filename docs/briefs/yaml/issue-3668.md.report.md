Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_cleanup.nika tests/compiler/tests/drive_cleanup.stdout tests/compiler/tests/drive_actions.stdout
Commit: drive: free the ledger tree's and target/release's incremental/ after the ledgers and the perf gate, and sweep dead fs::scratch trees
Body: New drive_drop_incremental(TARGET, STEP) in scripts/drive.nika removes TARGET/incremental, except while a cargo or rustc names TARGET's absolute path in its arguments or environment (CARGO_TARGET_DIR), or `--release` when TARGET is target/release. It also runs drive_sweep and logs `CLEANUP after STEP freed N MB, M MB free: TARGET/incremental K MB, S stale sandboxes` (nothing when there was neither). It is called at the end of drive_ledgers_refresh_on (target/ledger-target/fast, after every merge round's and every batch's ledgers) and after the LOCAL perfgate step (target/release). drive_sweep now also removes $TMPDIR/nikaia-scratch-<pid>-<n>-<nanos> (fs::scratch outside a test) whose pid is gone, both here and in the between-batch cleanup. `--drop-incremental TARGET` runs the step cleanup alone, for the test. No Rust, no lowered file.
Fixes: #3668
Pushed: local 414309b93c39c2d43767f72f7a162f325a47ae89
Tests: drive_cleanup (extended: a dead process's scratch tree goes and a live one's stays; --drop-incremental removes the incremental dir and keeps it while a fake cargo with CARGO_TARGET_DIR runs; the subcommand does not exist on HEAD, so the new lines fail there) and drive_actions (blessed: the dry-run cleanup text names the scratch trees) pass. Also run: drive_ledgers_tree drive_merge_one_side drive_merge_shared_checkout drive_relower drive_pull drive_push_rounds drive_scripts_only drive_badges_head drive_perf_lines drive_wake drive_time_up drive_improve_plan a_toolchain_module_is_not_part_of_std: pass (drive_ledgers_tree and drive_relower first showed the new line with a wrong path, target/ledger-target/incremental; fixed to target/ledger-target/fast/incremental, and the line now prints only when something was removed or kept)
Gate: green
Deviation: The before/after merge-round timing was not run live; it is read from the yaml lane's driver logs (drive.*.log, to 2026-12-13). The 12 merge rounds that came right after a cleanup that removed target/*/incremental took a median of 286 s to build (totals 584-920 s). The 35 other rounds took a median of 200 s (totals 407-1377 s). So a cold tree-target build costs about +85 s, about 11 % of a typical 750 s round, at the issue's 10 % line. The ledger-target deletion is kept anyway, since the issue's fallback keeps it too.
Found: none
Needs: none
Changelog: The driver frees the ledger tree's and target/release's incremental caches after the ledgers and the perf gate, and removes the scratch trees of dead processes, so one block no longer fills the disk (#3668).
Issue: wrong I3: the fallback in To build ("keep only the scratch cleanup and the release/ledger-target deletion") keeps everything the first item builds, so the 10 % test decides nothing; it probably meant to drop the ledger-target deletion or a target/fast one; broke I5: Done when (a block stays above 1 GB from 6 GB free) can only be checked on a live driver session, not in a builder run
Owner: none
Comment: none
Friction: none
Disk freed: test cache 4.2G, 6.5G free on /, 0 new cache entries over 100 MB
Reviewed: 123cd9fe320218f8aa073db0cf31b500354c3a93ccb730f0228d40956fb6aaa7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
