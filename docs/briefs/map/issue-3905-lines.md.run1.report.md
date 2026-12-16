Result: blocked
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: none (nothing built; dependency check before the first edit)
Gate: green
Deviation: none
Found: #3905 depends on an open issue: the supervisor's comment of 2026-12-15 on #3905 says "this issue waits for it (`blocked`)" of "std map: a text key of up to 16 bytes kept as words beside the slot" (#3913), whose state in the prompt is open and which no commit of the last 400 names as fixed (`git log -400 --grep='#3913'` empty)
Needs: #3913
Changelog: none
Issue: broke I13: the brief name (issue-3905-lines) points at What-is-left item 1 (lines() needle), which does not itself need #3913, but the issue's last supervisor comment marks the whole issue as waiting for #3913; if item 1 is meant to run now, it should be its own issue without that dependency
Owner: none
Comment: none
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Needs: #3913, #3918
Supervisor: 2026-12-15: accepted as blocked; #3905 is the performance lane's (map label dropped), #3918 closed.
