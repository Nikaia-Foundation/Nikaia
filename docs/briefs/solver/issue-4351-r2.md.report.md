Result: partial
Files: packages/logic/src/sv_pb.nika packages/logic/src/sv_row.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: 8b9c731f plan the PB cut and write it to the book only when kept; e81afe2c cut step reads literals once, imply by coefficient, per-level asserting, RowSum::total merges once; 0b78f949 watch keeps its coefficient
Body: on l030 the search is the same as at HEAD (18673 conflicts, 48684105 visits, 5503 cuts) and callgrind falls from 40.53 G to 32.22 G Ir (-20.5 %, about 3900 conflicts/s estimated from 3100); every kept cut is still replayed and checked (ADR-270), and a dropped cut is never written to the book
Part: #4351
Pushed: local 0b78f949
Tests: nikaia test packages/logic 124 passed; PB compare at 10 s 68/77 (r1 67), wrong 0, disagree 0; colouring 12/19 (3COL 7/11 + Instances3col 5/8); QF_LIA 578/581, wrong 0, disagree 0
Gate: green
Deviation: none
Found: none
Needs: more cuts to reach 4500 conflicts/s on l030 and 13/19 colouring files; shares at 0b78f949: learn_conflict 30 % (pb_cut 12 %, pb_clause 10.6 % on 529k farkas reason clauses), pb_propagate 25 %, propagate_clauses 21 % (BCP), sv_check_from replay 18 % (SvReplay::step farkas/combination 2.2 G)
Changelog: Pseudo-Boolean conflicts cost a fifth less: a cut is planned over its literals and reaches the proof book only when kept; propagation and implication read coefficients directly
Issue: broke I5: the 4500 conflicts/s target comes from no reference run, and wall time on the shared machine swings 20-40 % (l030 ran 7.8 s in the compare under load), so only Ir can be compared
Comment: #4351 Fact: Solver PB | l030 callgrind Ir 40.53 G (be70782ea) -> 37.70 G (8b9c731f) -> 32.89 G (e81afe2c) -> 32.22 G (0b78f949), stats identical, 2026-12-20; shares at 0b78f949: pb_propagate 8.1 G, propagate_clauses 6.9 G, sv_check_from 5.87 G, pb_cut 3.9 G, pb_clause 3.4 G, pb_imply 2.2 G
Friction: wall time cannot be measured on the shared machine (no /usr/bin/time, 20-40 % swing), so the conflicts/s criterion could only be estimated from Ir
Disk freed: none; target/nikaia-project-tests 569M, / 37G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: accepted the partial (l030 40.5 G -> 32.2 G Ir, PB 67 -> 68/77, colouring 12/19, QF_LIA 578/581, 0 wrong); the I5 point is right, the follow-up #4408 counts its target in Ir; #4351 closes with this round.
