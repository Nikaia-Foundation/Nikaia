Result: partial
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_dimacs.nika packages/logic/src/sv_sat.nika packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_shrinks_learned_clauses.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/symmetric_copies_are_searched_once.nika packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout packages/logic/src/sv_inproc.nika packages/logic/tests/a_sat_inprocessing_round_runs_at_level_zero.nika packages/logic/tests/a_sat_inprocessing_round_runs_at_level_zero.stdout 
Commit: logic: the SAT search runs an inprocessing round at growing intervals (#4435 step 1)
Body: At a restart, first after 500 conflicts and then every 500 n log10(n + 9)^2, `solve` hands the irredundant clauses to `inprocess` (new sv_inproc.nika): the units propagated, the XOR explanation clauses purged, the clauses a level-zero literal satisfies dropped with a logged deletion, the watches rebuilt. The stats line gains `inprocessing rounds`; tests with 500 conflicts and more search on from a changed clause set, so their counters move, no answer does. The counter helper of symmetric_copies_are_searched_once read a figure only where a comma or the line's end followed.
Part: #4435
Gate: green
Reviewed: 17b3c30caa9f81667e12698c23a96bee1157d4b9ad39ad4e3251e62c013789c5
Pushed: local 01dfa40315e2b1e376a634da8aa3625b71a1b2f7
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
