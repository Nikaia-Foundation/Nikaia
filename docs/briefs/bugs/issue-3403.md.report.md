Result: partial (left: the commit; the test files and this report are ready, run commit.nika on this report once .git/MERGE_HEAD is gone)
Files: tests/compiler/tests/an_early_return_in_a_mut_self_method_keeps_the_type_rule.nika tests/compiler/tests/an_early_return_in_a_mut_self_method_keeps_the_type_rule.stdout
Commit: Tests: an early return in a mut self method keeps the type rule, the false NK1300 the fix for #3652 removed (ADR-369 D2)
Body: The issue's probe (`struct Countdown { left: i64, assert(left >= 0) }`, `fn step(mut self) -> i64 { if self.left == 0 { return 0 } self.left }`) already compiles on develop 6595925bf and prints 3; `return null if` and `if .. { return null }` pass too, `check --asserts` proves the rule at the return. The refusal "self is not a whole number the prover reads" was removed by 27ff80ab9 "A write to a field in a mut self method is learned by the walk" (Fixes #3652, 2026-12-12), which made a mut self method's fields prover names with the rule at entry; the issue was filed 2026-12-06, before it. The new test pins the four shapes (early return of a value, return null if, if-block return null, return before a field write), on a count above zero and at zero.
Fixes: #3403
Pushed: local 3b888bcdce19b1a306b63f3053de8115183190c8
Tests: new an_early_return_in_a_mut_self_method_keeps_the_type_rule green with --both-settings (12 asserts proved); fails-before not run: no binary before 27ff80ab9 is kept, the fix is a test pin only (I13)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: commit.nika refused for over an hour (00:42 to 01:39 UTC) because the driver's merge of develop stayed open (.git/MERGE_HEAD), so the finished test could not be committed; scripts/probe.nika --file refuses a scratchpad path, so the probe ran with nikaia run in the scratchpad
Disk freed: none (target/nikaia-project-tests 1.8G, / 6.6G free, no new entry over 100 MB)
Reviewed: b6ca5b3b5482968dbf5b1dacb9869616c390f1d4c1d5d8e2ea5d80600efde0c4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: accepted; merge completed by the supervisor, test committed with commit.nika (3b888bcdc)
