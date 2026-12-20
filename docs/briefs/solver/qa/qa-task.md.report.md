Result: done
Files: tests/compiler/tests/solver_regress.nika tests/compiler/tests/solver_regress.stdout
Commit: tests: solver_regress records the RwMutex file's new case count (3234)
Body: the cut-family commit made RwMutex-PT-r0100w0010-RF-00 need 3234 cases instead of 3296; fewer work, the 4096 budget still holds, so the expectation and its comment follow.
Pushed: local d07a0dfef1857bb62e718c103ccbf6960688ba7c
Tests: nikaia test --filter solver_regress ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: a065433f7313618026f3bd37d1e3aaab830382b44172a2bc9e6e62e063486a0d
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
