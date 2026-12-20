Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none (blocked before the first edit; no probe run, no build)
Gate: green
Deviation: none
Found: #4359 waits for #4358 (Kani mode's harnesses unwind to a bound below std's 16-lane group load), which is still open: the issue's probe is `stored` from #4358 and the driver comment of 2026-12-20 says this issue waits for #4358
Needs: #4358
Changelog: none
Issue: broke I13: the issue is labelled for building while its own driver comment says it waits for the open #4358; the dependency belongs in the body as `Needs #4358`
Owner: none
Comment: none
Friction: none
Disk freed: none (nothing built)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
