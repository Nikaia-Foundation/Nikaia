Result: blocked
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: none (blocked before the first edit, nothing built or run)
Gate: green
Deviation: none
Found: the issue's comments (driver, 2026-12-15, twice) say it waits for #3912, and #3912 is open (prompt's state list); Done when also names the branch weights of #3920 ("@cold, @likely and @unlikely: a branch weight a program writes (ADR-370 D3)"), which is open too
Needs: #3912
Changelog: none
Issue: broke I4: the body names no dependency line (`Needs #3912`), only the driver's comments say it waits for #3912; Done when needs #3920's weights without a `Needs #3920` line
Comment: #3915 Builder run 2026-12-16 stopped before the first edit: #3912 (named as the wait in the driver's comments) and #3920 (whose weights Done when uses) are both open. The owner comment that hands it to the map lane does not lift the #3912 wait; set `ready` once they are closed, or drop the wait in a comment.
Friction: the issue was queued while its comments still name an open dependency (#3912)
Disk freed: none (no build, no cache entries created)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
