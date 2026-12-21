Result: partial
Files: none
Commit: none
Body: the only failed test, drive_watch, passes on HEAD's binary: alone twice, and four at once. Nothing to fix forward.
Fixes: none
Pushed: no
Tests: drive_watch ok x6 (target/fast/nikaia, not older than crates/); the batch failure was in "a second watch": the driver the "runs" step started was not seen alive, so it was started again (log "ended: started again" for "runs: watched").
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: drive_watch looks load-sensitive (drive_watch_alive: `ps -o stat= -s PID` finds no process of the stub's session); not reproduced, so no cause is claimed.
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
