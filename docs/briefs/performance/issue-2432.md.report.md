Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_relower.nika tests/compiler/tests/drive_relower.stdout
Commit: drive: a merge both sides fail to re-lower tries their emitter
Body: drive_merge_regenerate gets a third side: when the conflicted lowered paths fail from theirs and from ours, they take their side again (MERGE_HEAD), the compiler of their commit is built in the tree target with drive_tree_exe (where LOWER finds it), the merged index is lowered with it first, then BUILD and LOWER run until settled as before; it prints `MERGE <sha8> re-lowered with their emitter <paths>`, and only all three failing escalates (the reason names each side). drive_relower gets the case `their emitter` (a stub cargo writes the tree it built from as the compiler; the stub LOWER fails unless that compiler is their commit's), and every non-example case gets that stub cargo so the both-fail cases never reach the real cargo.
Fixes: #2432
Tests: drive_relower passes (blessed; the two escalating cases now show the third try); the new case escalates on HEAD's drive.nika (`re-lowering failed (lower-std before the build from theirs, lower-std before the build from ours)`); pre-push green; no other test reaches the path (`trying ours` only in drive_relower.stdout)
Gate: green
Deviation: the test is in drive_relower (the `--merge-fetched LOWER BUILD BADGES` form, beside the #2253 case), not drive_pull's `--pull` form: both reach drive_merge_regenerate through drive_merge_try, and drive_relower already holds the stub BUILD/LOWER cases
Found: none
Needs: none
Changelog: Driver: a merge whose lowered-file conflict neither side can re-lower with the old compiler is re-lowered with the compiler built from the incoming commit (an emitter change such as Box to Boxed), instead of escalating.
Issue: complete
Friction: none
Disk freed: none
Reviewed: da10c2911c83ceb932f6d78b92d4b771bd24bc8bc86f2c83647cf7e3a1bb6753
Pushed: local 3ac5e416094f62a70271a1018840d54614292cff
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
