Result: done
Files: scripts/gate.nika scripts/proved.nika scripts/drive.nika
Commit: gate, proved: their paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D13, D14)
Part: #2473
Changelog: scripts/gate.nika and scripts/proved.nika open their paths under a literal root; proved.nika refuses a report path outside the working directory, and drive.nika writes the bounds report into the worktree it measures
Reviewed: 24963bb09b92f32631077c618d1cf601b370b6ca34f10697e111357fb07bc34b
Pushed: local 5ea50e6eb47e1651954ed5772e8d99bbd0e69206
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
