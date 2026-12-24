Result: done
Files: tests/compiler/tests/known/lower_std_test_block_for_takes_at_last_use.nika tests/compiler/tests/known/lower_std_test_block_for_takes_at_last_use.stdout
Commit: known defect: a `for` in a test block `lower-std` checks lends at the list's last use
Body: `lower-std` checks a compiler file's `test` block as the block it is, and there a `for` over a list nothing reads later lends, so `enrol(team, one)` is NK1102 where ADR-views-v5 D34 says the loop takes the elements.
Part: #3809
Changelog: none
Tests: fails on $NIKAIA_OLD: line 1 `last use: exit 1` with NK1102, expected `exit 0`
Gate: green
Reviewed: 1b556e2e48f53179e31b46fca54310856c153836085b83dde6a05dcb12ec19b8
Pushed: local f3e7fa896ecd79de6bdc8991ba017ff3a5e3587f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
