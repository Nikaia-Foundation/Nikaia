Result: partial
Files: tests/compiler/tests/known/a_function_stores_a_view_through_a_lent_lock.nika tests/compiler/tests/known/a_function_stores_a_view_through_a_lent_lock.stdout
Commit: tests: a function that stores a view through a lent lock, as a known defect
Body: Pins the probe of #5668 and its other ways to the lock (a field, a local, a for, set, a call handed on); fixed by the next commit.
Part: #5668
Gate: green
Changelog: none
Reviewed: 384eff28223e20723cdc55a6ddafd809b522c32c8e264d25ce35464be313e373
Pushed: local 7ce0aa56e6b8f8250d4e3fc28574d7dfeaf0bd07
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
