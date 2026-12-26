Result: partial
Gate: green
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_gates.nika packages/logic/src/sv_inproc.nika packages/logic/src/sv_rod_line.nika packages/logic/tests/a_sat_eliminates_by_gate_definitions.nika packages/logic/tests/a_sat_eliminates_by_gate_definitions.stdout packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_shrinks_learned_clauses.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout 
Commit: sat: gate definitions found by the elimination, tested on files that reach a round
Part: #4435
Changelog: The SAT engine finds gate definitions (equivalence, AND, ITE, XOR) when it eliminates a variable and leaves out the resolvents they make redundant.
Reviewed: bf582b1833fe8d8f276e99e42f2b84978f27a531e834a7b11312db4dee164601
Pushed: local 38f88a5d2b1e6a45718f354ed384a20fd698dd97
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
