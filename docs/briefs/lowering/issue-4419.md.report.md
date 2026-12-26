Result: partial
Pushed: none
Tests: Baseline, cold lower-std with $NIKAIA_OLD 398641bdc (salted cache): wall 110.2 s; panics laps: logic 15.88 s, compiler 24.24 s, small ledgers 0.04/0.17/0.00 s. The tally build's cold run gave byte-identical crates (diff -rq empty): wall 109.9 s; panics laps 16.10 s and 22.66 s. No change was committed, so there are no after figures. The instrumentation was removed and re-lowered; the tree is clean at HEAD.
Gate: green
Deviation: Walk counts per ledger (body walks / full entries / framed / invariant rounds / walk 3): logic 20,091 / 7,911 / 8,040 / 3,932 / 208; compiler 45,309 / 21,640 / 20,941 / 2,620 / 108. Full entries that repeat a (start, entry facts, turn guesses) key: logic 1,685, compiler 3,676 (17-21 %).
Deviation: Top loops by walks. Compiler: bounds_derived.nika:342/363 564 each, :338 348, maps.nika:1785 287, :1755 245, :1790/1794/1799/1804/1810 245 each. Logic: sv_smt.nika:963/965 290 each, sv_xor.nika:753 252, sv_pre.nika:177 240, sv_encode.nika:303 234, sv_strategy.nika:413 230. In mp_lines the full walks of the loops in a row grow linearly with position: 14, 28, 42 ... 210.
Found: none
Needs: supervisor decision
Supervisor: 2026-12-20: accepted as the count; option c approved (resume the re-walk at the first skipped loop from a snapshot; proofs and output unchanged), #4419 rewritten with the counts, Cause traced, rebuilt as brief issue-4419-b.
Changelog: none
Issue: wrong I7: walk 3 of an outer loop (its walk with the guesses) runs only 208 times (logic) and 108 times (compiler) of 20,091/45,309 loop-body walks. The repeats come from loops in a row: bounding_past_loop's trial (#2918) and the #3111 skip of a trial_settled loop make every earlier loop's bounding_past_whole re-walk the whole tail (mp_lines: loop k walked 14k times). 12,828 of 29,551 compiler full or framed entries ran with past_trial>0.
Issue: No option fits *Done when* exactly. (a) is not exact: wanted, after_proven, kept and missed are read from walk 1. (b) a memo by start plus entry facts is capped at about 20 %, below the asked 25 %, and must replay the arena ids, the walk.entries fresh names and the kept/asked records. (c) resuming a trial's re-walk at its first skipped loop, not from the loop past it, needs a snapshot of the walk at the skip. Whether that design, or a change to the trial scheme of #2918/#3111, is wanted is a supervisor decision.
Comment: #4419 Counts on a cold lower-std at 398641bdc. Walk 3 runs 208 times (logic) and 108 (compiler) out of 20,091/45,309 body walks. The cost is loops in a row: each skip of a trial_settled loop (#3111) makes every earlier loop's past_whole re-walk the tail, quadratic (maps.nika mp_lines: loop k walked 14k times; bounds_derived.nika derived_of 564). Exact identical-key repeats are 17-21 %. The fix target should be the trial re-walk in bounding_past_loop/bounding_past_whole, not the nested invariant search.
Friction: none
Disk freed: scratch copies deleted; target/nikaia-project-tests 2.2G; / 14G free (80 % used); no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
