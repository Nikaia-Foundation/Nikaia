Result: partial
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_dimacs.nika packages/logic/src/sv_inproc.nika packages/logic/src/sv_rod_line.nika packages/logic/src/sv_sat.nika packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_shrinks_learned_clauses.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout packages/logic/tests/a_sat_eliminates_variables_and_reconstructs_the_model.nika packages/logic/tests/a_sat_eliminates_variables_and_reconstructs_the_model.stdout 
Commit: logic: the SAT search eliminates variables by clause distribution (#4435 step 2)
Body: An inprocessing round replaces the clauses of a variable by their non-tautological resolvents where these are no more than the clauses plus a bound (0 growing to 16, kissat's `eliminatebound`), each resolvent a logged RUP step, each removed clause deleted from the log and kept on a reconstruction stack. `solve` replays the stack on a model before the XOR extension, so the model holds against the file's own clauses. Variables of XORs no clause spells out stay. `elim=0` turns it off; the stats line counts eliminated variables, removed clauses and resolvents. The counters of nine tests move; one answer does, a ring of parities with nothing gathered, `unknown` within 3000 conflicts and now `unsat` after 1024.
Part: #4435
Gate: green
Reviewed: 5d56cbe49165276cc6236e81b83c8331d00d2b9564fcfe2e2ba5179aeb74e2d5
Pushed: local 14116830b6af54ed579ed9bd1954d1bb68115a53
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
