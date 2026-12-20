Result: blocked
Pushed: none
Tests: built To build 1+2 on the rod (not committed): simplex checks stopped at the pre-pass's share (`SvSimplex.pivot_stop`, set from `SvParams.within_share` that only `sv_strategy_lineality` sets), pass charged `cut.work`; `solver.nika run tests/solver/exact` sage2 226770 -> 10166/walk+lineality (Done-when 1 holds); the 67 unbd-sage+cut_lemma seeds (target/smtlib/qflia/seeds) solved 53 -> 48 (lost sage1, sage5, sage12, sage16, sage22, all found before by a cut query whose one check overran 384 to 5000-44000), PAR-2 12589.8 -> 7334.7, 2026-12-19 at 9fffc96ad; the same stop in every search (within_share on by default): exact 4 -> 2 solved, seeds 22 solved
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: issue #4089's Done when cannot hold with its To build 1 at the default budget of 1024 cases: the 53 seed files are solved only because one check runs far past its share (sage2's search needs ~9500 work in one check, sage16's cut query ~5000), so a stop at the share drops the seeds to 48 (pre-pass only) or 22 (every search); decide whether (a) the stop applies to the pre-pass only and 48 is accepted, (b) the pre-pass gets a share of its own beyond half the budget, or (c) the rod's budget is raised and the files are measured honestly; no decision yet
Changelog: none
Issue: broke I5: the Done when (sage2 near 9780, 53 seeds solved) is reachable only while a check overruns its share, which To build 1 forbids; with the stop in the lineality pre-pass alone sage2 reaches 10166 but the seeds 48, with it everywhere sage2 is unknown at 1026
Comment: #4089 Measured 2026-12-19 at 9fffc96ad: one final check of the first cut query (share 384) pivots 108426 times, 216990 work; the search proper then needs one check of 4693 pivots (9524 work) under a share of 384. Stopping the pre-pass's checks at their share (simplex `pivot_stop = budget.cases / sv_cases_per_pivot()`, set only for the pre-pass's searches) and charging the pass `cut.work` gives sage2 10166 but the 67 seeds 48 solved (was 53: sage1, sage5, sage12, sage16, sage22 were found by a cut query check overrunning to 5000-44000); the stop in every search gives exact 2/4 and seeds 22. The patch is about 60 lines in sv_simplex.nika (field `pivot_stop`, `stopped()` in both feasible loops), sv_smt.nika (`sv_smt_simplex`) and sv_strategy.nika (`within_share`, `q` in the pre-pass, `charged = cut.work`); it waits for the choice of what the Done when should be.
Friction: none
Disk freed: removed my two target/solver-rod builds; target/nikaia-project-tests 569M, / 43G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Needs: #4180
