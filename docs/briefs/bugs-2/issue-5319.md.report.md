Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_check_branch.nika tests/compiler/tests/drive_check_mark.nika tests/compiler/tests/drive_check_mark.stdout tests/compiler/tests/drive_check_turn.nika tests/compiler/tests/drive_check_turn.stdout
Commit: The check for the mark runs HEAD's script and compiler, not the shared tree's
Body: drive_check_start copies the compiler of the driver's HEAD and `git show HEAD:scripts/drive.nika` into the claim (drive_check_copies); `--check-wait`, the merge and `--check-short` run on these two copies. The script names every other file from its working directory, so its copy finds them. What is tested is unchanged: every step takes `target/fast/nikaia` of the worktree it runs in (drive_exe), and std's process module takes the launcher's variables out of a child's environment, so the driver's compiler does not reach the steps. A HEAD without scripts/drive.nika starts no check and says so; the three tests that start checks therefore commit a copy of the script where they had an ignored symlink, and drive_check_turn's ESCALATE lines now name that commit.
Fixes: #5319
Pushed: local 77eea6788b78a1b736ccf0e87b1c531840d88e78
Tests: drive_check_mark has two new cases (a script that does not compile, uncommitted before the check starts, and written while the check runs) and prints which compiler ran the short checks; on the unfixed script it failed ("its process ended without a result", "no verdict of the short checks (exit 1)"), with the fix both are green. `nikaia test --filter drive_`: 52 passed, 0 failed. warnings.nika and pre-push.nika green. No Rust or compiler .nika changed, so no build, lower-std or clippy was run. Not run: a real check on the live lane.
Gate: green
Deviation: the test is two cases in drive_check_mark.nika, not a file of its own: a new file would repeat its whole bench
Found: The CI waiter also runs the uncommitted scripts/drive.nika of the shared tree. Cause traced: drive_waiter_start (scripts/drive.nika) sets `script` to `realpath scripts/drive.nika` and starts `'{exe}' run '{script}' -- --ci-wait ...`. Probe, that command line run by hand on a copy of the script with the line `fn half( {` added at its end: `nikaia run /abs/scripts/drive.nika -- --ci-wait abc suite.log exit-abc develop` gives exit 1, "error: Expected `)` here, but found `{`", and writes no exit file, which drive_settle_wait reads as a gone waiter: it starts it once more, then escalates "the CI waiter of <sha8> ended twice without a result". Expected: the waiter runs the script as committed at HEAD, as the check for the mark does (drive_check_copies, #5319). By reading only, not run: drive_proved_start starts `--proved` from the same realpath, with its output thrown away.
Needs: none
Changelog: none
Issue: complete
Friction: `nikaia fmt` rewrote all of scripts/drive.nika and the three drive_check tests, which are not in its style on develop; the format was taken back and only the change's own hunks kept
Disk freed: 0; target/nikaia-project-tests 3.8G, / 14G available, no new cache entry over 100 MB
Reviewed: fb2d2668e7f1d265d935f3d45267f2f4078a005871afd9bb0f1d4cf7499e2583
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
Supervisor: 2026-12-25: auto-accepted (Result/Deviation as written)
