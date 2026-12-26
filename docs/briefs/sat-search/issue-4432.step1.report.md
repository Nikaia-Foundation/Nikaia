Result: partial
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_lists.nika packages/logic/src/sv_pb.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_xor.nika packages/logic/tests/a_later_bigint_stage_has_its_own_budget.stdout packages/logic/tests/a_sat_eliminates_by_gate_definitions.stdout packages/logic/tests/a_sat_eliminates_variables_and_reconstructs_the_model.stdout packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_shrinks_learned_clauses.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/a_sat_walks_to_better_phases.stdout packages/logic/tests/pseudo_boolean_cuts_through_clauses.stdout packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout docs/solver-research.md
Commit: The SAT core's propagation scans each watch list in one piece
Part: #4432
Body: Steps 1, 3, 4 and 5 of #4432. A scan borrows the watch list, the clauses and the values once; moved watches wait in a buffer until it ends; a visit that moves no watch writes nothing to the clause; level, trail place and reason stand in one 16-byte record per variable. Ir per propagation on the three files 385/288/511 -> 315/246/412 (docs/solver-research.md 7.11, with the profile beside kissat's). The order within the watch lists changes, so the tests' search counters move; answers, models and proof verdicts are the same. A resume place per clause cost 357/275/465 and is not used.
Changelog: The SAT core takes about a sixth fewer instructions per propagation
Tests: `nikaia test` in packages/logic: 218 passed, 2 inline counter strings updated and run again alone, passed
Gate: green
Reviewed: 949db07352796b3a753d3d5c369e31b7156c362715938cbecc9eb9a74bd63213
Pushed: local 42ac03fb11eeb9566d25df4e45a3e6b3b8ad7e38
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
