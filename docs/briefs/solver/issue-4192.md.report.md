Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_pin.nika tests/compiler/tests/drive_pin.stdout
Commit: drive: a pinned lane keeps its compiler and short-checks its package with it (--repin, --handover)
Body: DIR/pin.txt (binary:, commit:, package: lines; defaults target/pin/<lane>/nikaia, packages/logic) pins a lane: drive_builder and drive_suite log `PIN <sha8> kept` instead of merging origin/develop, drive_land pushes queue/<lane> without the merge, the builder's PATH has the pin dir first and its brief gets a "Pinned compiler" section, and a change only in the package (+docs) is short-checked by `nikaia test` in the package with the pin (`SUITE <sha8> pinned: N passed`). `--repin DIR` merges develop, builds HEAD's committed tree, tests the package with it, then moves it onto the pin and rewrites pin.txt (red keeps the old pin and logs why); `--handover DIR` lowers std with HEAD and runs the solver_/prover_ tests of tests/compiler. Lanes without pin.txt run as before.
Fixes: #4192
Tests: new drive_pin (fails on HEAD's drive.nika: unknown --pin-choice falls to a build); nikaia test --filter drive in tests/compiler 40/40 (drive_relower red once under load, green alone); nikaia check scripts/drive.nika no errors; pre-push green
Gate: green
Deviation: --repin builds the compiler from HEAD's committed tree in target/ledger-tree (drive_tree_exe) instead of copying target/fast/nikaia, which may hold other agents' uncommitted changes; --handover is a subcommand the supervisor runs, not a step of the loop
Found: none
Needs: none
Changelog: Driver: a lane with pin.txt works against a pinned compiler; --repin renews it, --handover checks the solver and prover tests on HEAD (#4192)
Issue: wrong I7: "where drive_builder sets PATH today" — drive_builder/drive_agent set no PATH (only drive_watch_start does); the pin PATH was added to drive_agent's agent.nika run (built); docs/supervisor.md names target/pin/solver/commit, the issue pin.txt (followed the issue)
Comment: #4192 built: create docs/briefs/solver/pin.txt (or run `nikaia run scripts/drive.nika -- --repin docs/briefs/solver`, which writes it) to pin the solver lane
Friction: none
Disk freed: none needed (test cache 569M, / 42G free)
Reviewed: 94bd51807e498d722ef11e73b6f41b1b6ae0e92336262a570880efd437a49faa
Pushed: local 011d800b992244c9f93fdb3eaf4ecfca729d958c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
