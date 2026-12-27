Result: partial
Files: scripts/agent.nika scripts/drive.nika docs/supervisor.md docs/warnings.baseline tests/compiler/tests/agent_leftovers.nika tests/compiler/tests/agent_leftovers.stdout tests/compiler/tests/drive_check_turn.nika tests/compiler/tests/drive_check_turn.stdout
Commit: agent.nika: claude runs in a session of its own, and what it leaves running ends with it (#5079)
Part: #5079
Body: Part 2 of the issue. claude and all it starts carry NIKAIA_AGENT_RUN=<lane dir>/<session id>; after the run (its end or the time limit) agent.nika ends what is left of its session or carries the mark in any session, one LEFTOVER line each, which drive.nika logs. claude's standard output now goes to a file: a leftover that held the pipe kept agent.nika waiting after claude had ended.
Tests: agent_leftovers new (on HEAD's agent.nika nothing is ended, and the second case runs into the time limit), agent_* (7) green, drive_check_turn (logs LEFTOVER) green, warnings green
Gate: green
Changelog: none
Issue: complete
Reviewed: 89633c8359e94681045f2488ec95a62c63679c26894c99bc7ffb28df7e88145a
Pushed: local a1eba9b881cf9100a9e418ed5af6f5a0e1b84963
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
