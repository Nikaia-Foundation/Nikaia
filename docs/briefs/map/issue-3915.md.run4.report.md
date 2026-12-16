Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none
Gate: green
Deviation: none
Found: #3915 waits for #3912 (the driver's comments, 2026-12-15, name it as the wait) and for #3920 (@cold/@likely/@unlikely branch weights, ADR-370 D3, whose weights the issue's Done when puts into the table), both open per the prompt's state list; stopped before the first edit, nothing read or built.
Needs: none
Changelog: none
Issue: broke I5: the owner comment hands #3915 to the map lane but does not say whether the #3912 wait still holds, so the issue is queued while its dependency is open (second run blocked on the same wait)
Comment: #3915 Builder run 2026-12-16 (second) stopped before the first edit again: #3912 (the driver's named wait) and #3920 (whose weights Done when uses) are both still open. Set `ready` once both are closed, or drop the #3912 wait in a comment if it no longer applies.
Friction: the issue was queued again although its driver comments name an open wait (#3912) and nothing since lifted it
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-16: accepted; the waits are lifted. #3912 (e01fd47c) and #3920 (9dfdf2bd, ac7e6937) are built on this lane's tree and queued on queue/map; they stay open only until the red lane integrates the queue (#3826). The next run builds on them.
