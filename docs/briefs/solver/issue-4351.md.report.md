Result: partial; left: almost3reg-l030 at about 2700 conflicts/s (target 4500) and 12/19 colouring files proved at 10 s (target 13); the next shares are search, not proof: pb_propagate 23 %, propagate_clauses 17 %, pb_cut 22 % (callgrind, l030, rod 8db1351a)
Files: packages/logic/src/sv_row.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_check.nika packages/logic/src/sv_pb.nika packages/logic/tests/pseudo_boolean_colouring_counts_its_conflicts_and_cuts.nika packages/logic/tests/pseudo_boolean_colouring_counts_its_conflicts_and_cuts.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: pseudo-Boolean conflicts learn and check cuts with a third less work
Body: callgrind on almost3reg-l030 (18673 conflicts, same stats throughout) went from 60.9 G Ir at HEAD to 41.2 G (-32 %), wall 13 s to 6.9 s. SvRowSum adds short rows as terms and merges once (SvBook.sum, SvReplay.combination), with literal sources added in place (add_lit), no lit_bound row built. SvAssumes dedupes literals with a stamp, not a sort, and memoes a reason's assumed literals. The checker's farkas tests coverage with left_out (stamps), not the quadratic contains. pb_cut finds the latest false literal by trail position, not a scan with marks. pb_learn rewinds the book when no cut is kept (-2.4 G). Every cut is still logged and replayed (ADR-270); no check is skipped
Part: #4351
Tests: nikaia test packages/logic 121 passed; new pseudo_boolean_colouring_counts_its_conflicts_and_cuts (Grötzsch graph: 22 conflicts, 20 cuts); PB compare at 10 s 67/77 (was 66), wrong 0, disagree 0; QF_LIA at 10 s 578/581 (was 571), wrong 0, disagree 0
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Pseudo-Boolean solving is faster | Conflict analysis and its proof check do about a third less work on the colouring files (almost3reg-l030: 13 s to 6.9 s); every learned cut is still checked.
Issue: wrong I7: counter propagation over learned cuts was not the main cost; at HEAD on l030 the proof check took 31 %, SvAssumes::assumed 16 % and the fallback reason clauses (pb_clause/farkas) 15 % (callgrind, rod 6bbb, 2026-12-20)
Owner: none
Comment: #4351 Fact: Solver PB | almost3reg-l030 callgrind 60.9 G Ir (HEAD 6bbb) to 41.2 G (rod 8db1351a), 2026-12-20; remaining split: learn_conflict 38 %, pb_propagate 23 %, pb_cut 22 %, sv_check_from 18 %, propagate_clauses 17 %; pb=through on l030 is slower (15.9 s)
Friction: scripts/solver.nika compare without --files prints only "no .smt2 files"; the QF_LIA set path (target/smtlib/qflia) is in no brief
Disk freed: none; cache 569M, disk 38G free of 252G, 0 new cache entries over 100 MB
Reviewed: 898cfdef081f1be984f9d900d64c765ea479270b2b8166d3a623ed528f007900
Pushed: local d1fd7d442a656eec73fe9d34d386ea4b29913467
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: accepted the partial (l030 60.9 G -> 41.2 G, about 1500 -> 2700 conflicts/s, colouring 12/19, PB 67/77, QF_LIA 578/581, 0 wrong); r2 takes the search shares (pb_propagate, pb_cut, propagate_clauses) the report names
