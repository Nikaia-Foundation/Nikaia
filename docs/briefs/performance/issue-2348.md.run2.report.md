Result: blocked
Files: none
Commit: none
Body: Stopped before any reading or edit: the issue's comments name #490 and #1851 as dependencies ("waits for #490, #1851", the driver's last comment, after #2406 was pushed in 0.0.1499); neither is in the prompt and `git log -400 --grep='Fixes #490'` / `--grep='Fixes #1851'` find no fix, so both count as open (#1819).
Pushed: none
Tests: none (nothing built)
Gate: green
Deviation: none
Found: none
Supervisor 2026-11-20: wait settled, the D16 box is built in 0.0.1499 (#2406); comment posted on #2348
Changelog: none
Issue: broke I4: the issue's body names no `Needs #N` while its comments make it wait for #490 and #1851; if #2406 (the D16 box, done in 0.0.1499) was the only real dependency, the comment chain should say #490/#1851 no longer block it, else the driver keeps holding it and a queued run stops at the dependency check
Owner: none
Comment: #2348 The run stopped at the dependency check (settled by the supervisor's comment of 2026-11-20)
Friction: the issue was queued although the driver's own last comment named #490 and #1851, still open; the run spent its first turns on the dependency check only
Disk freed: none (nothing built)
