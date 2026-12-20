Result: partial
Files: packages/logic/src/sv_simplex.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/tests/a_cut_family_turn_goes_on_where_it_stopped.nika packages/logic/tests/a_cut_family_turn_goes_on_where_it_stopped.stdout packages/logic/tests/a_cut_lemma_check_turns_to_bland_on_a_stall.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: a cut family's turn goes on where its last turn stopped, so the early rounds' cases are not searched again
Body: sv_strategy_turns keeps each family's engine (SvLive, sv_smt_search_live); a simplex final check that runs out of cases with pausing on keeps its open branch frames (paused) and resumes them at the next check; assert, push_level and a backtrack below the paused level drop them. Item (b) of #4287; items (a) and (c) as in Issue and Tests.
Part: #4287
Tests: logic package 122 passed (pinned 011d800b); the new test a_cut_family_turn_goes_on_where_it_stopped pins 40008 cases, and a_cut_lemma_check_turns_to_bland_on_a_stall moves 61594 to 40008 cases; QF_LIA, all 581 files at 10 s, old rod vs new on 2026-12-20 (HEAD a3481f780): 578 solved in both, 0 wrong, 0 lost or changed answers, total wall 130.4 s to 121.9 s; compare --timeout 10 on unsat-cut_lemma_01_002: ours 446 ms to 310 ms (z3 95 ms)
Gate: green
Deviation: none
Found: none
Needs: owner decision: the Done-when figures are not met (ours 310 ms, not below 300 ms; pivot is 55 % inclusive of 1.78 G Ir on cut_lemma_01_002, not below 30 %); 42 % of pivot's self cost is the merge loop of sv_row_eliminate_into and 26 % the gcd reduction (sv_row_reduced, sv_content), so a further cut needs fewer pivots, not cheaper ones
Changelog: Cut families resume their search: each turn of the gomory and hermite families goes on from the simplex branches and SAT trail its last turn left, instead of starting over (cut_lemma_01_002: 61594 to 40008 cases, 446 to 310 ms)
Issue: wrong I7: item (a) is already built; a pivot works on integral i64 rows with a double-width fallback (sv_row_wide_moved) and a big stage on overflow (sv_simplex.nika pivot, sv_row.nika sv_row_eliminate_into)
Comment: #4287 Warm start built (Part #4287): 61594 to 40008 cases, 446 to 310 ms on cut_lemma_01_002; slowest seeds 737/477/377/413 to 495/330/244/160 ms; pivot is still 55 % inclusive (merge loop 42 %, gcd reduction 26 % of its self cost)
Friction: nikaia check needs a FILE and the package has no single-file check, so each compile went through scripts/solver.nika compare (rod rebuild, about 1.5 min)
Disk freed: none; target/nikaia-project-tests 569M, / 38G free (46 % used), no new cache entry over 100 MB; /tmp/s4287 scratch removed
Reviewed: 986771a8e5ab7b23dd524bb5f6da3b1882abf61ab3fd7d621139ae350f357c1e
Pushed: local 34d7ae5c51103ac9dd8b2cb3746aeb4cb477ea19
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: accepted the partial (cut_lemma_01_002 446 -> 310 ms, 61594 -> 40008 cases; QF_LIA 578/581, 0 wrong); not an owner decision: the remaining figures (below 300 ms, pivot below 30 %) move to #4373 (fewer pivots); #4287 closes with this round.
