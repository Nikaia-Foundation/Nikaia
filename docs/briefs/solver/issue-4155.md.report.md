Result: partial
Files: docs/solver-research.md packages/logic/src/sv_pb.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/tests/pseudo_boolean_cuts_are_deleted.nika
Commit: 046cf842 (learned cuts deleted), 5aaaade3 (watched PB propagation, pb_watch param, sv-params-8), a2d9db8f (research 3.3 figures)
Body: pb_reduce runs on every clause reduce: it deletes up to half of the learned cuts, worst glue first, among those with glue above 2 that no analysis read since the last call; it logs Delete for each cut's bound entry and removes the cut from occ and the watches. The pb_cut steps are logged and deleted at once. Every constraint wider than pb_watch (default 0, so every constraint) propagates through RoundingSat watches: a cursor search and a per-backjump epoch skip. The pending path re-searches the watches before it implies. Fixed on the way: a stale-watch Farkas panic, by watching false literals not yet processed (pb_open) and calling pb_watch_more on the pending path.
Fixes: none
Pushed: local a2d9db8f
Tests: nikaia test --project packages/logic --filter pseudo_boolean 4/4 ok (new pseudo_boolean_cuts_are_deleted with rows reduced/default/counted, 12 cuts deleted, visits 146025 vs 157042 counted), filters cut 13, pigeonhole 2, parameter 1 ok; lower-std fixpoint clean; cargo fmt clean; pre-push ok. Compare 10 s: PB 66/77 (target met), 0 wrong; QF_LIA 571/581, same answers as r3, 0 wrong (target met); colouring 10/19, NOT >11 (3COL 6/11, elffers 4/8); conflicts/s over the 9 unproved files 1708 -> 1971 (deletion) -> 1976 (watches); peak 1337 -> 1080 MiB
Gate: green
Deviation: touched sv_smt.nika (cuts_deleted/visits stats, watch_from setup) and sv_strategy.nika (reduce_first and pb_watch params, sv-params-8), outside the issue's file list, because the parameters and stats live there
Deviation: the watch cut-off is pb_watch=0 (every constraint watched): at 40 cases, cut-offs 3/8/64 cost 3-19 % more instructions than 0 on almost3reg-l030 and elffers almost3reg-l035; counters stay only behind the parameter
Deviation: pseudo_boolean_cuts_through_clauses.stdout changed `through: proved 32/` to `through: proved 9/` (the same answer, a different search order under watches); the issue asked for the existing tests to stay unchanged
Deviation: item 4: the pb=cuts pick was kept as it was, since colouring did not gain a file
Found: none
Needs: supervisor decision: the colouring target (>11/19) is unmet. Callgrind of almost3reg-l030 at 150 cases (25.17 G) puts 53 % inclusive in cut learning: pb_cut 30 %, SvBook sum 16 %, farkas 16 %, combine 11 %, sv_row_sum 9 %. The suspected cause, not yet checked, is one book Combine plus one row sum per resolution step in sv_pb.nika pb_cut. A follow-up issue should log the cut derivation once per conflict.
Changelog: Learned pseudo-Boolean cuts are deleted and propagate through watches. The solver now deletes learned PB cuts the way it deletes learned clauses (by glue and use, logged in the proof), and propagates PB constraints through RoundingSat-style watches (new parameter pb_watch, params sv-params-8). This gives 15 % more conflicts per second and a 20 % lower peak on the colouring set; PB 66/77 and QF_LIA 571/581 are unchanged.
Issue: meets docs/issues.md; the Done-when figure (>11/19 colouring) assumed propagation was the cost, but the measurement shows cut learning dominates
Owner: none
Comment: none
Friction: none
Disk freed: target/nikaia-project-tests 569M, / 44G free of 252G; no new cache entry over 100 MB; no own clone or nikaia-scratch
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-19: accepted as partial; the remaining colouring gap is filed as #4176 (proof logging once per linear stretch), queued next.
