Result: done
Files: packages/logic/src/sv_xor.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_smt.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.nika packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout docs/solver-research.md
Commit: logic: switch off a gathered XOR component whose rows rarely propagate
Body: Each dense component counts its row checks and hits from the first restart on. From the third restart, a component made only of XORs gathered from clauses is switched off at a restart when it has 1000 or more checks and under 1 % hits: its rows are no longer queued, it leaves var_in, and its reason rows stay. Native x XORs and concat sums stay on. The stats line gains "xor switched off: K of N dense components, C checks, H propagated or conflicted" only when K > 0. On ad9eb96b to 30k conflicts, xor_propagate falls from 10.94 % to 2.39 % of solve (9.40 G to 8.48 G Ir in all), with the same conflicts, decisions and propagations; see docs/solver-research.md 7.1.
Fixes: #4457
Pushed: local a51be4332c1854535c2b8df6067d0c3e0f10d415
Tests: nikaia test in packages/logic, 127 passed, the xor_ programs with unchanged output; the new test xor_a_component_that_does_not_propagate_is_switched_off (gathered component switched off, native x stays on) fails on HEAD's package (no switched-off line); callgrind and rod runs on ad9eb96b, tseitin 41d14756/42f1311c and cryptography-simon 84282cd4/8af30680: same answers
Gate: green
Deviation: the issue's start value 10 000, judged at every 10 000th check from the first, reached only 5.49 % on ad9eb96b (55 of 104 components stay under 10 000 checks), so the start value is 1000. Judged from the first check, it also cut off rows still at work, a parity that hits only near the bottom of a descent: "xor chains over formulas" in sv_smt.nika (CDCL(T), no restarts) went from proved to unknown (cases), and a 200-atom two-chain DIMACS kept 0 of 1000 early checks though 15 % hit over the run. So counts start at the first restart, and components are judged at restarts from the third on
Found: none
Needs: none
Changelog: The SAT search switches Gauss-Jordan off for a component of gathered XORs whose rows propagate or conflict in under 1 % of their checks; termination-analysis/ad9eb96b spends 2.4 % instead of 10.9 % of its search in XOR propagation.
Issue: broke I5: the start value of 10 000 checks cannot meet the 3 % of Done when on ad9eb96b, and checks counted from the start judge a long parity before any descent reaches it; broke I2: "the three files of #4441" are named nowhere the run can read (#4441's 7.1 is not committed), so 7.1 records ad9eb96b and four XOR files of the same sample
Owner: none
Comment: #4441 #4457 added docs/solver-research.md section 7.1 (Gauss-Jordan switched off where rows do not propagate); #4441's own section on ad9eb96b should become 7.2 or merge into it
Friction: none
Disk freed: about 49 MB of scratch rod builds and callgrind files; target/nikaia-project-tests 569M, / 37G free (48 % used), no new cache entry over 100 MB
Reviewed: 650729d510f2643eaab28e78ed4786c86a1bbec55e21f1b3e25e251bbd56de69
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
