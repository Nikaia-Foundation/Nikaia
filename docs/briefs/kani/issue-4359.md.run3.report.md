Result: blocked
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: none (no edit; the dependency check ended the run before the probe)
Gate: green
Deviation: none
Found: #4359 depends on "Kani mode's harnesses unwind to a bound below std's 16-lane group load" (#4358), which is open; its fix (commit "Kani mode unwinds to the run's bound of 17, one named constant, and the Kani run names it", Fixes #4358) is on origin/queue/kani only, not yet on develop
Changelog: none
Issue: complete
Comment: #4359 Builder run stopped at the dependency check: #4358 is still open (its fix sits on queue/kani, not develop). Run again once #4358 is closed.
Friction: the issue was queued although its own comment says it waits for #4358, still open
Disk freed: none (nothing built)
Supervisor: 2026-12-20: accepted as blocked. #4359 waits until #4358's fix (f5cf178dd, on queue/kani) reaches develop and closes #4358.
Needs: #4358
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
