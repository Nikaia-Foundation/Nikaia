Result: partial
Files: packages/logic/src/sv_probsat.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_rod_line.nika packages/logic/tests/a_sat_walks_to_better_phases.nika packages/logic/tests/a_sat_walks_to_better_phases.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs packages/logic/nikaia.lock
Commit: A local walk for the SAT search's rephasing, off until measured (#4496)
Body: `sv_probsat.nika` holds a ProbSAT walk over the irredundant clauses after kissat 4.0.5 (`walk.c`); with an effort above 0 the stable mode's rephasing cycles original, inverted, best, walk, flipped, best, walk. It starts from the target phases and saves its best assignment only where that has fewer false clauses. It never answers. The effort is per mille of the propagations since the last walk (`xor:walk=N`; kissat takes 50), and 0, the default, keeps the cycle of before.
Part: #4496
Reviewed: 31306065351e5dfc14a596a73bb8b89635a59353563029e9fb97a3530275ec61
Pushed: local a2e98df5890c5cf2f69e199971d1fa24fee29060
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
