Result: blocked
Files: none
Commit: none
Body: Both red perf rows are red on develop, not broken by the unpushed commits (previous QA run's counts). Nothing committed, no baseline raised. fannkuch-redux-v3 counted again on the gate's binary at c1e6ac2c: 24,862,645 against 23,270,516 (+6.8 % raw), 98.6 % in the one inlined `fannkuch` loop.
Pushed: none
Tests: perf gate red in qa-input.txt: check.gate +2.30 % per token (limit 2 %; 1,125,824,342 at develop's d432dff221), fannkuch-redux-v3 +6.30 % (limit 1 %; 24,854,091 with the compiler of the baseline's own commit 483b934de4, both figures from the previous QA run).
Gate: red
Deviation: none
Found: no decision yet: perf row `fannkuch-redux-v3.nikaia` (x86-64 callgrind) does not reproduce its baseline 23,270,516, recorded in 483b934de4 (#4758): the compiler of that commit counts 24,854,091; probe `nikaia run scripts/perfgate.nika -- --only fannkuch-redux-v3.nikaia` prints `over 1%`; expected: green without a forbidden raise; cause unknown (suspected: recorded from another tree or binary; check: count the lane tree that printed 23,270,516); it blocks every push of a lane that counts the row.
Found: perf row `check.gate` is over 2 % per token on develop d432dff221 (1,125,824,342 against 1,062,689,445/28158); probe `nikaia run scripts/perfgate.nika -- --only check.gate` prints `over 2%`; expected: within 2 %, about 0.3 % (3.4M instructions) less per token is enough; cause unknown; CI skips the x86 perf job, so develop does not show it.
Needs: owner decision on the fannkuch-redux-v3 baseline (a raise is forbidden to agents), and the red lane for check.gate on develop
Changelog: none
Issue: complete
Owner: May the fannkuch-redux-v3 baseline be re-recorded at about 24.86M, given that its own recording commit counts 24.85M, or must the 23.27M be met in code?
Friction: second QA run on the same two rows: the driver has no way to pass a row already red on develop, so each batch is red again; CI run 51525646664 skipped `suite / perf`. Disk freed: scratch dir only. Attribution: no commit.
