Result: done
Files: scripts/drive.nika
Commit: drive.nika proves the lane directory where it arrives: guards in main and the hooks, every helper under drive_here (ADR-raw-sinks-1 D11-D14)
Body: The 18 fs::Root::Anywhere sites left after the fix for #2470 (qa-input, unpushed.txt, suite.log, exit file, brief .running, focus.txt, queue, report exists) open under drive_here() = Dir("."), whose run-time check (ADR-108 D3) proves the name; that alone cleared all 47 path warnings. The lane directory is guarded with path::is_below where it arrives (main before the loop, drive_focus after reading focus.txt, the --cleanup, --wake and --run-body hooks), message and exit 2 (escalate in focus). drive_child_exe names the child compiler as drive_tree_target()/fast/nikaia (relative, the file drive_tree_exe builds) instead of realpath's output, which cleared the two process::run program warnings in drive_restart. The hooks that take a file (--focus-next, --focus-issue, --rewrite) are not guarded: they read under drive_here, and focus_rotation passes them paths that are not lane directories.
Fixes: #2475
Tests: nikaia check scripts/drive.nika: 0 NK1308 (49 before), 4 NK1350 hints already there before; the 37 tests/compiler programs naming drive.nika (drive_*, focus_rotation, found_collected, ...) 37 passed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: drive.nika opens every lane path under the checkout root and refuses a lane directory that is not a relative path below it (exit 2), so `nikaia check scripts/drive.nika` reports no NK1308.
Issue: wrong I5: the issue counted about 110 NK1308 left after the fix for #2470, and HEAD had 49 (47 path warnings, two per call site, plus 2 `process::run` program warnings the issue did not name)
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 1.6G, / 11G free, no new cache entry over 100 MB
Reviewed: b1c5f8c6cd28a10e6955750512f01eb774051b04a1ea15117bc4b1cab390bca2
Pushed: local 849192cb2f2a27241f1ee35f6250ecdb83a960c7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
