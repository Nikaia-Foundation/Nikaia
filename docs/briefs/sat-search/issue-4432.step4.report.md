Result: partial
Files: docs/solver-research.md packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/rod/src/main.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_gates.nika packages/logic/src/sv_inproc.nika packages/logic/src/sv_lists.nika packages/logic/src/sv_pb.nika packages/logic/src/sv_probsat.nika packages/logic/src/sv_rod_line.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_stream.nika packages/logic/src/sv_xor.nika packages/logic/tests/a_later_bigint_stage_has_its_own_budget.stdout packages/logic/tests/a_sat_eliminates_by_gate_definitions.stdout packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_shrinks_learned_clauses.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/a_sat_walks_to_better_phases.stdout packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout
Commit: The SAT core keeps binary clauses in the watch lists only and holds a third less memory
Part: #4432
Changelog: The SAT core keeps clauses of two literals only in its watch lists; on the hardware model it now peaks at 46 MiB instead of 69, on the other two files at 17.9 and 9.8 MiB (18.3 and 10.1 before)
Gate: red
Tests: packages/logic whole run 207 passed, 14 failed on counters and one test that connects the lists itself; those corrected and run again, all passed; solver_regress passed; pre-push area tests and warnings green, but `derived` red: nikaia.derived in this commit records the hashes of 12 files as reformatted by mistake and put back; the next commit corrects it
Reviewed: 6aa300ca751f8cbc2a67033a796c9ea41c2654d24a11223f6c526450a1504843
Pushed: local 487366256fe880b12cca7840855d02e0edc7440a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
