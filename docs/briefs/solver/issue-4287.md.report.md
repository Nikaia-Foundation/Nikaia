Result: partial
Files: packages/logic/src/sv_simplex.nika packages/logic/src/sv_strategy.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/tests/a_check_that_crosses_to_bigint_often_keeps_its_stack.nika packages/logic/tests/a_cut_lemma_check_turns_to_bland_on_a_stall.nika packages/logic/tests/a_cut_lemma_check_turns_to_bland_on_a_stall.stdout packages/logic/tests/smtlib/cut_lemma_01_002.smt2
Commit: logic: a simplex check turns to Bland's rule once a leaving variable moves again, on a conjunction with large coefficients
Body: Measured on unsat-cut_lemma_01_002 at e9ec4b04c: the final stage had 1130 cases and 68356 pivots (about 60 per case); 643 checks took 64-111 pivots each (48244 pivots), because the entering rule by coefficient keeps taking variables that entered before, until Bland's rule takes over at 64; pivot 40k Ir self per call. New setting bland_repeat (SvParams, sv_params_set, SvSimplex): once a leaving variable makes its bland_repeat-th move into or out of the basis in one check, Bland's rule takes over. The lattice pick (no disjunction, large coefficients) sets it to 2; sv-params-12. Cutting bland_after for every query instead lost 8 c_inference files at 10 s (bland_after=0: 568 solved; 8: 571; base 576). Two expectations moved: the pipeline test's cube>gomory>search on problem__003 goes from unknown (cases) 1024 to refuted 94; the BigInt-crossing test (#4065) pins bland_repeat=0 so it keeps its 1131 crossings.
Part: #4287
Tests: logic package 119/119 (pinned nikaia 011d800b); new test a_cut_lemma_check_turns_to_bland_on_a_stall prints proved 61594 and failed on the unfixed strategy (printed proved 245578); QF_LIA 581 files at 10 s, 3 jobs at once: 576 solved, 0 wrong, the same 3 timeouts as base (the RwMutex and SharedMemory SMPT files, c_inference 80_80_71_17_unsat); seeds cut_lemma 02_005 1869->649 ms, 01_002 1640->460 ms, 02_008 1211->453 ms, cut_lemmas 03_012 2828->866 ms, problem__006 603->40 ms
Gate: green
Deviation: Done when not met: compare on cut_lemma_01_002 gives ours 435 ms against z3 143 ms (machine loaded, 2026-12-20; target below 300 ms). The five slowest seeds files' pivot share went from 62.0 % to 49.3 % (callgrind: 33.0 G to 13.2 G Ir in total), target below 30 %
Found:
Needs:
Changelog: The simplex turns to Bland's rule as soon as its coefficient rule stalls on a conjunction with large coefficients: Griggio's cut_lemma seeds are solved about 3x faster (cut_lemma_01_002 1.6 s -> 0.45 s)
Issue: wrong I7: 187592-295536 is the rod's work (1 + 2 x pivots), not branch-and-bound cases. 01_002's final stage has 1130 cases and about 60 pivots per case, so the cause is the number of pivots per check, neither the case count nor the cost of one pivot. The issue's two fixes already exist: backtrack keeps the basis (warm start), and pivots run in i64, then double width, then BigInt
Comment: #4287 Left after this commit, measured 2026-12-20 on cut_lemma_01_002: (1) pivot cost, at about 40k Ir self per pivot over about 20 dense rows with coefficients in the millions, 49 % of the five slowest seeds files; (2) the earlier stages of the doubling budget, which take 44 % of the pivots (13.5k of 30.8k) before the final stage proves the file; (3) Bland's rule from the start takes 7.7 pivots per case against 14.4 now, but it loses c_inference files, so a better entering rule is still open
Friction: none
Disk freed: 2.8 MB scratch callgrind files; target/nikaia-project-tests 569M, / 38G free, no new cache entry over 100 MB
Reviewed: ff52d1861f9dad0e3464895cf36384858d4b4f5afbdd2246951f3663650e1f51
Pushed: local cae95ee58d6622c077ee56eea402b68df8f456c5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: accepted the partial (cut_lemma_01_002 1.6 s -> 0.45 s, pivot share 62 -> 49 %, 0 wrong); #4287 stays open for what its comment names: a better entering rule than Bland-from-the-start, and the doubling budget's early stages
