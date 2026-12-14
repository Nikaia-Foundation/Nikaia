Result: done
Files: tests/compiler/tests/ledgers_lists_and_checks.nika
Commit: ledgers_lists_and_checks runs ledgers.nika without --exe: the script takes the compiler running it, an absolute --exe is refused (ADR-raw-sinks-1 D18)
Body: e63470270 made scripts/ledgers.nika refuse an --exe outside the working directory (exit 2); the test passed an absolute one with dir: set elsewhere. Without --exe the script uses env::current_exe, the compiler that runs it.
Part: #2694
Pushed: local 6d69321421a601e295a2938f726d826e5abe1c84
Tests: ledgers_lists_and_checks ok (--both-settings), drive_ledgers_tree ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: 9636111f8a18f48da56408985f1ac06608199a0d9c4c44b0a4b010c9f027dc80
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
