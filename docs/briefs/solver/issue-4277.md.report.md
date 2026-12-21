Result: done
Files: scripts/drive.nika docs/supervisor.md tests/compiler/tests/drive_queue_met.nika tests/compiler/tests/drive_queue_met.stdout
Commit: drive: a wait whose Fixes is on the lane's own queue is met (MET #M on queue/<lane>); integration is collected
Body: New drive_met_on_queue(DIR, NUMBERS) runs one `git log --grep=^Fixes --grep=^Reopens origin/queue/<lane> HEAD ^origin/develop` and returns the waits a `Fixes #M` there finishes (newest of Fixes/Reopens decides, as drive_fixed_in), with the fixing sha8; drive_not_met_on_queue drops them and logs `MET #M on queue/<lane> (<sha8>)` once per log file. Wired into the three wait filters (drive_queue_prune's report waits and body waits, drive_queue_issues' waits), after drive_issue_open and drive_not_fixed_on_develop, so only open waits cost the one git call. New subcommand `--queue-met DIR N...` for the test. The integrator (`--integrate`, red) counts only its own ref, not HEAD, since its HEAD holds the queues it merges (item 2). docs/supervisor.md: new bullet on met waits and collected integration (handover when the lane chooses, at least daily or when another lane needs a fix, `--handover DIR` first).
Fixes: #4277
Tests: new tests/compiler/tests/drive_queue_met (probe repo: #11 on HEAD and #12 on queue/solver met, #13 only on queue/bv held for solver and met for bv, #15 fixed then reopened held, #10 on develop and #14 `Part of` not met) passes; on HEAD's drive.nika `--queue-met` is unknown and prints no MET line; drive_queue filter 6 passed; pre-push green
Gate: green
Deviation: the batched check runs after drive_issue_open (the issue said before): only open waits need it and a closed one then logs no MET line
Found: none
Needs: none
Changelog: Driver: a lane starts the dependants of an issue whose fix is already on its own queue ref (`MET #M on queue/<lane>`), without waiting for the integration; a fix on another lane's queue still holds the wait, and integration is collected (owner, 2026-12-20).
Issue: rules-gap: item 4 asks the lane to hand its ref over when it chooses, but the red watcher still wakes on every new queue tip and no mark tells a handed-over ref from a merely landed one, so the collected integration rests on the sessions talking to each other
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 569M, / 38G free, no new entry over 100 MB)
Reviewed: f559d6d215c815674fa4f10967cb2865481e84154af3348f9debf62234889cff
Pushed: local dbd266b902ce9ef27d1138217b702d9777db0f75
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
