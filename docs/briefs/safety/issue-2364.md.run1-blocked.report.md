Result: blocked
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: none run (blocked before the first edit)
Gate: green
Deviation: none
Found: #2364 depends on #2216 (the environment is the operator's, ADR-397 D1): both driver comments on #2364 (2026-11-20) say it waits for #2216, still open; `git log -400 --grep='Fixes #2216'` finds no fix, only 7c71533c3 "The environment is the operator's except a CGI host's names" as `Part of #2216`
Needs: #2216
Changelog: none
Issue: broke I4: the dependency on #2216 is not on its own `Needs #2216` line, and the text says #2216 is "built in 7c71533c" although that commit is only `Part of #2216` and #2216 is open
Owner: none
Comment: none
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2216
