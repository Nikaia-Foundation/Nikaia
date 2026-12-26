Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none
Gate: green
Deviation: none
Found: To build item 2 of #1932 needs a new warning code "from the block the supervisor reserves when the build starts", but neither the brief nor docs/supervisor.md names a reserved NK block for #1932 (grep of 'reserved' and NK in both, 2026-12-07); builder-facts Core: a brief that needs a new NK code without a reserved one is blocked at once (issue-1318)
Needs: supervisor decision: reserve an NK warning code (one, for the collect-only-re-read warning of #1932) and name it in the brief
Changelog: none
Issue: broke I9: the issue needs a new NK warning code but no block was reserved before it was queued
Owner: none
Comment: #1932 Builder run 2026-12-07 stopped before the first edit: no NK warning code is reserved for this issue. Reserve one in the brief, then requeue it. The probe now needs `s.scalars.collect()` (NK1353 for `chars()`).
Friction: the driver queued an issue whose To build needs a new NK code without reserving one, which cost a run
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #3477
