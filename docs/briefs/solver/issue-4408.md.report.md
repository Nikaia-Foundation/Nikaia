Result: done
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_encode.nika packages/logic/src/sv_pb.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/tests/pseudo_boolean_colouring_counts_its_conflicts_and_cuts.nika packages/logic/tests/pseudo_boolean_colouring_counts_its_conflicts_and_cuts.stdout packages/logic/tests/pseudo_boolean_cuts_are_deleted.nika packages/logic/tests/pseudo_boolean_cuts_are_deleted.stdout packages/logic/tests/pseudo_boolean_cuts_through_clauses.nika packages/logic/tests/pseudo_boolean_colouring_builds_reason_clauses_where_analysis_needs_them.nika packages/logic/tests/pseudo_boolean_colouring_builds_reason_clauses_where_analysis_needs_them.stdout
Commit: logic: clause learning on at-most-one pseudo-Boolean rows, reason clauses counted
Body: New feature SvBoundedFeatures.unit (rows of 0/1 columns, coefficients ±1, constant 0 or -1 in the `row <= 0` normal form). sv_strategy_pick sets pb=clauses where every row is unit (colouring files) and keeps cuts for other one-sign rows (subsetcard). SvPbStats.reasons counts the reason clauses pb_clause builds, shown in the stats line as `reason clauses N`. Tests with cuts now name pb=cuts. fmt rewrapped two lines of HEAD in sv_pb.nika.
Fixes: #4408
Tests: nikaia test in packages/logic 126/126 ok; new test printing reason clauses (Grötzsch graph: clauses 224, cuts 29); pre-push green. l030 callgrind 9,062,070,184 Ir (HEAD d5425cecf 32,223,985,958). PB set at 10 s 72/77 (HEAD 68/77), colouring 16/19 (HEAD 12/19), SUMINEQ 11/13 and subsetcard 31/31 unchanged, 0 wrong. QF_LIA 655 files at 10 s: 578 against 575 solved, 0 wrong, none lost.
Gate: green
Deviation: To build item 1 was already built at HEAD: pb_imply stores the constraint as the reason (sv_pb_reason()-k) and pb_reason builds the clause only when analysis reaches it, so I changed the strategy pick instead (item 2, the largest share).
Found: none
Needs: none
Changelog: Colouring-shaped pseudo-Boolean queries learn clauses: where every row is at most one or at least one over 0/1 columns, the solver learns clauses from constraint conflicts instead of cuts (almost3reg-l030 32.2 G to 9.1 G instructions; colouring 16/19 at 10 s, from 12/19), and the stats line counts reason clauses.
Issue: wrong I7: the reason clauses are not written at propagation time. Callgrind at d5425cecf shows pb_clause called 528,861 times from learn_conflict and 410 from pb_imply (level 0 only). They come from cut-mode conflicts that fall back to a clause (9,424 fallbacks in 15,608 PB conflicts).
Owner: none
Comment: #4408 Fact: Solver PB | 2026-12-20 d5425cecf: l030 cuts 32.22 G Ir (learn_conflict 9.67 G, pb_propagate 8.12 G, propagate_clauses 6.91 G, checker replay 5.87 G); pb=clauses 1.2 s against 5.7 s; unwatched PB reasons tried and made it worse (43.97 G). After the fix: 9.06 G, propagate_clauses 33 %, pb_propagate 13 %.
Friction: my first set run used the engine `new` without `cases=1099511627776`, and a SUMINEQ run answered `unknown (cases) 1024` in 0.05 s, which looked like a regression. The encoded constant (`x+y+z>=1` is the negation of `x+y+z<=0`) cost one rod build to find.
Disk freed: 0 (target/nikaia-project-tests 569M, / 37G free of 252G, no new cache entry over 100 MB)
Reviewed: ec965bcb86622bdc8730a353e4515f0d6c8b9122c6a550b8640544fd5a360b89
Pushed: local 527adfc9987079b19042bd10fe8d8f98e08473a6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
