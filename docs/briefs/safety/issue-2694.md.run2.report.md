Result: partial
Files: scripts/slot.nika
Commit: slot picks the directory BASE lies below without taking it from BASE (ADR-raw-sinks-1 D18)
Body: Steps 1 so far: d66fd4ff0 (a copy proved where it is bound), a8424a67e (drive proves its pids, git words and paths), 3c79b49b (slot binds the cwd or cache root itself, so its root path passes by D18 item 4 and D11). Step 2 (run3 patch: run-time check of an option sink under warn) was built, its tests passed and pre-push was green, but it is not committed: 52 NK1308 option sites remain in scripts/drive.nika and are checked at run time under warn, so the driver's absolute paths (drive_waiter_file, the --ci-wait EXIT file, worktree paths from git) would be refused because is_operand refuses a leading `/`. Saved as docs/briefs/safety/issue-2694.run4.patch plus issue-2694.run4.new/ (the new test and step3.py, which adds the Vec[String] check, id -4), for the next run.
Pushed: local 3c79b49b
Tests: nikaia check of every scripts/*.nika: only drive.nika warns (52 option sites, 0 errors); slot run with a cwd BASE and a cache BASE, exit 0; pre-push green; lowered/ clean after lower-std
Gate: green
Deviation: none
Found: OutsideProof::operand_proved (prover_calls.nika, traced) accepts a returned value whose first part is a literal or a clean or operand name, but not a root path or a call to a function that hands back an operand, so `fn waiter(sha: String, kind: String) -> String throws { return abs("target/x") + f"/wait-{sha}.{kind}" }` (abs returns `fs::Root::Dir(cwd).join(given).path().to_text()`, with cwd = `fs::canonical(".", fs::Root::Dir(".")).display()`) used as `process::run("rm", ["-f", waiter(sha.clone(), "pid")])` with sha = `cli::args()[1].clone()` draws NK1308 today under `nikaia check`; by D18 item 1 (an element whose first part is not outside passes) it should pass
Needs: drive.nika's 52 option sites proved (the absolute ones first), then apply run4.patch, then run4.new/step3.py, for #2694
Changelog: none yet (slot.nika only proves its own argument)
Issue: fits I1-I13; step 2 cannot land before step 1 covers drive, which the brief ordered but whose size (52 sites, absolute paths) it did not say
Friction: `nikaia fmt scripts/slot.nika` reflows lines nobody touched, so it was reverted by hand; the earlier context ran out mid-run
Disk freed: none; target/nikaia-project-tests 1.6G, / 7.7G free, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-03: accepted as partial; the Found was filed as #2810 (closed); later commits (99f289616 and others) cut drive.nika from 52 option sites to 7; step 2 (run4.patch) waits until those are proved, the next run of #2694 takes them first and moves step3.py into Nikaia.
