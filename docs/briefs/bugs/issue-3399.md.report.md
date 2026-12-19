Result: partial
Pushed: none
Tests: none run, nothing changed; probe on develop 3c8c8b249 (2026-12-14, `NIKAIA_LOWER_TIMES=1` with a fresh salt, `lower-std --sysroot` on a git archive of HEAD, load about 3.4 of 4 cores): `ledger panics` takes 76.6 s for packages/logic and 14.1 s for std (with `--locked`: 85.3 s / 15.0 s), against 19.0 s / 13.1 s at c7b8cec8b, so the issue still holds and logic got worse (78 commits, about 36k lines of packages/logic since then)
Gate: green
Deviation: no fix built: within the time box no cause was found that the suspected fix addresses (below)
Found: none
Needs: supervisor decision: the remaining cost is walks whose read return/field summaries truly change between rounds, plus new checked keys from batch halving. Cutting it needs either a fixpoint that starts from the previous round's held set when the summaries only weaken (a soundness/monotonicity claim, no decision yet) or fewer, larger batches in rules_holding_why (bounds_rules.nika 2833-2973)
Changelog: none
Issue: wrong I7: a temporary rule-walk miss trace in rules_check_once showed about 75 s of logic's 83 s are checked-cache misses. In bounding_returns_round there are 1419 "reads" misses (38.3 s), whose read summaries (pending, at_least/at_most, below/within/under, range) truly changed, mostly in SvSimplex's pivot_row/explain/check/big_move. The other misses are new keys: fields_round 1008 (19.7 s) and returns 1343 (17 s), from batch halving (pivot_row: 14 walks in one fields round, given sizes 3350-3805, 212, 148, 136). Keeping held sets across rounds (the suspected fix) only saves walks with unchanged inputs, which already hit the cache. std's rule-walk misses are only about 1.5 s of its 14 s, so its cost lies elsewhere. Ruled out: a repeated book-alone plus searching pre-walk, since `--locked` passes, so bp_pre_walks adopts its trace
Comment: #3399 Probe 2026-12-14 at 3c8c8b249: ledger panics takes 76.6 s for logic and 14.1 s for std. About 75 s of logic's time is checked-cache misses, from changed return/field summaries (38 s, SvSimplex) and from new keys from batch halving (37 s); held-set clearing is not the cost. #3318 is not addressed
Friction: a cold `lower-std` of a HEAD copy costs 7-8 minutes per measurement, and the miss trace needed a hand-patched lowered file (reverted)
Disk freed: scratch HEAD copy and the instrumented binary; target/nikaia-project-tests 1.8G, / 6.5G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: accepted as partial; findings posted on #3399, next step there: fewer, larger batches in rules_holding_why; the issue stays ready
