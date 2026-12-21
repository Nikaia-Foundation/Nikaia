Result: done
Files: packages/logic/src/sv_strategy.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_nl.nika packages/logic/tests/a_lineality_space_is_projected_to_find_a_model.nika packages/logic/tests/a_lineality_space_is_projected_to_find_a_model.stdout packages/logic/tests/smtlib/sat_unbd_sage14.smt2 docs/solver-research.md packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs tests/compiler/tests/solver_run.stdout tests/compiler/tests/solver_sample.stdout
Commit: logic: project the lineality space out by unimodular column operations, so the sage seeds find their model
Body: Probe: sage14/24/8/13/10 spent the whole budget in the simplex's branch and bound on the #4016 cut query (no conflict, no decision; sage14 1,226,756 work at 10^8 cases). sv_lineality_project brings the integer rows to column echelon form by checked unimodular column operations (x = U·y), drops the kernel columns, searches the projected query and lifts its model through U, checked against the original (ADR-solver-reformulation-v1 D1); default lineality "all" = projection, bound, equality by turns; sv-params-11. Four unit expectations moved: the projected turn costs 1 work on an unsat query whose proof D1 does not take (256->257, 128->129, 0->1), sv_nl sat-refined 9->8, branch-depth 10->2 work.
Fixes: #4234
Tests: logic package whole: 108 passed, 4 failed on shifted figures only, updated and each rerun green; tests/compiler solver_run/solver_sample re-blessed (sage2 226770->3626 work, unsat-gcd 0->1, sample PAR-2 109.7->48.0); pre-push all green incl. area-tests and derived (ledgers rebuilt); new a_lineality_space_is_projected_to_find_a_model (sage14: project/all refuted, both unknown at 2048 cases, the old default's line shows the unfixed result; the unfixed parser refuses "project"/"all"); seeds compare --timeout 10: all 21 sage sat in 8-32 ms vs z3 15-109 ms (sage14 9/16 ms), within 2.1x; QF_LIA at 10 s 575/581 (was 571 under #4155), 0 wrong, no family loses a file, z3 573 (target/research/issue-4234-qflia.txt)
Gate: green
Deviation: remedy is an exact unimodular projection of the lineality space, neither lattice-direction branching nor a widened box, and the lineality stage gates itself on its probe (no new sv_strategy_pick rule); an LLL step on the projected query was tried in a scratch prototype and gained little, so not built
Found: none
Needs: none
Changelog: The solver projects a query's lineality space out exactly: Bromberger's satisfiable unbounded seeds (sage14 included) now find their model in milliseconds, as fast as z3
Issue: met I1-I13; the To build's two remedies were options, the probe showed a third (projection) solves all six
Friction: scripts/solver.nika run has no --engine new:PARAMS form, so a lineality setting could be tried only through a test program calling sv_line_stats; nikaia fmt on sv_nl.nika rewrote 170 lines not mine (file restored from HEAD, own line reapplied)
Reviewed: c71f646f7364e394d03e9b5a6918c248d9547cb4d5cd39ad1a8b54235f4c7798
Pushed: local a7d74c781c3f1791b25cb517ed11d5e713079fb4
Disk freed: 0 (cache 569M kept, 42G free of 252G; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
