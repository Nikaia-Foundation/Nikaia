Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_relower.nika
Commit: drive.nika: lock, merge, tree and brief helpers open their paths under the checkout root (ADR-raw-sinks-1 D11)
Body: the 30 remaining fs::Root::Anywhere sites outside the lane-directory helpers (drive_exe, drive_child_exe, the suite and merge locks, drive_proved, drive_merge_lower/try/regenerate/abort_paths, drive_suite_done, drive_lowered_dirs, drive_tree_move/exe, drive_ledgers_refresh_on, drive_launch's lock-dir writes, drive_workflow_scripts, drive_report_pushed, drive_post_brief, drive_cleanup) open under drive_here() = fs::Root::Dir("."); git rev-parse --git-dir names and realpath'd target/ paths are proved at run time (probe: an absolute target/fast/nikaia and .git/HEAD both exist under Dir(".")). Steps 1-3 for drive_read and the hook helpers, scratch and read_dir had landed in the earlier commits for #2577 and #2470. check scripts/drive.nika NK1308 89 -> 49; the 49 are the lane-directory helpers (drive_settle, drive_builder, drive_queue, drive_focus_end, drive_stop, drive_suite, drive_qa_input, drive_launch's suite.log, drive_queue_prune: next issue) and two process::run program warnings (447, 462). drive_relower's stub cargo and checkout compiler are now copies of the test compiler, not links out of the checkout, which Dir(".") refuses
Fixes: #2470
Pushed: local bcff04c3c94842e8f09805e3721702e0610e27b6
Tests: tests/compiler nikaia test --filter drive (29), focus_rotation, found_collected: all pass after drive_relower's stub copies its compiler instead of linking it (with the link, case "clean, an example, merge build" threw at fs::exists of target/ledger-target/fast/nikaia: Dir(".") refuses a link leaving the checkout, ADR-108 D3); check scripts/drive.nika NK1308 89 -> 49; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: drive.nika opens its lock, merge, worktree and brief files under the checkout root fs::Root::Dir(".") instead of Anywhere (ADR-raw-sinks-1 D11)
Issue: wrong I4: the figures (313 NK1308 at 111 lines, drive_read 66, mktemp and read_dir sites) predate the commits for #2577 and the earlier #2470 commit; at the start of this run steps 1-3 were already built and 89 warnings were left
Friction: none
Disk freed: none (cache target/nikaia-project-tests 1.6G, / 11G free; entries over 100 MB this run: rust-library-splice 841 MB, rust-library-user 757 MB)
Reviewed: 975aca601ba62f65c5b221d15190b8e05bab8ff1073b1ce2c43456ef2f95585f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
