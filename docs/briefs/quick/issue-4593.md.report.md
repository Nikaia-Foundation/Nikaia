Result: done
Files: none
Commit: none
Body: Nothing committed in this run. The fix for the reproduced cause (a `check` that adds a user-cache entry may walk the whole cache, `cache_settle`) already exists as 56dfcc22 on the performance lane ("Perf gate: each row is counted with an empty user cache of its own, not the caller's", Fixes #4593), backed up on drive-backup/performance but not yet on origin/develop nor in this tree. Built again here it would only conflict with that commit in scripts/perfgate.nika. This run adds the measurement that run lacked: a gate run by the driver itself. Until 56dfcc22 lands, a cache walk can still add a fixed cost to a row in this lane. The cause of the original run on 21809c23d stays unproved, its callgrind files are gone.
Pushed: none
Tests: One commit (d4ea2330e6), one container, callgrind-x86_64, 2026-12-22, `bare_env` in the tree, 56dfcc22 not. Driver's own gate (its callgrind files of 14:10) against `nikaia run scripts/perfgate.nika -- --only check.gate,check.chain` by hand: check.gate 1022017792 / 1022202111 (0.018 %), check.chain 539821451 / 539978751 (0.029 %), one run each. Per function (callgrind_annotate) most of the rest is `getenv` and its `strncmp`, 131 k of 184 k and 145 k of 157 k. No test run, since nothing changed.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #4593 Measured with the driver's own gate, on one commit (d4ea2330e6) in one container, 2026-12-22, with `bare_env` but without the empty cache per row: check.gate 1022017792 by the driver, 1022202111 by hand (0.018 %); check.chain 539821451 and 539978751 (0.029 %). *Done when* holds there. The fix for the cache walk is 56dfcc22 on the performance lane and is not on develop yet; keep this issue open until it lands. It conflicts with the quick lane's tree in scripts/perfgate.nika and tests/compiler/tests/perfgate_baseline.nika, among others.
Friction: The issue was queued in the quick lane at 14:23, although the performance lane's run had reported it done at 13:31. The brief's commit list names only commits on develop, so 56dfcc22 was visible only by searching the other lanes' backup refs, and the issue's last comment says "the gate now gives each row an empty cache" without naming the commit or its lane.
Disk freed: none; target/nikaia-project-tests 3.8 GB, / 31 GB free, large new cache entries not checked
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
