Result: done
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_encode.nika packages/logic/src/sv_pb.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_smt.nika packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count.nika packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count.stdout packages/logic/tests/a_sat_proof_log_is_held_to_its_step_limit.stdout packages/logic/tests/pseudo_boolean_colouring_builds_reason_clauses_where_analysis_needs_them.nika packages/logic/tests/pseudo_boolean_colouring_builds_reason_clauses_where_analysis_needs_them.stdout packages/logic/tests/pseudo_boolean_conflicts_learn_cuts.stdout packages/logic/tests/pseudo_boolean_cuts_through_clauses.stdout packages/logic/tests/pseudo_boolean_rows_are_encoded_as_cover_clauses.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout tests/compiler/tests/solver_regress.stdout 
Commit: logic: clausal pseudo-Boolean rows as cover clauses, learned clauses minimized
Part: #4075
Changelog: The solver enters an at-most-one or exactly-one row of a clause-learning pseudo-Boolean query as its cover clauses and minimizes each learned clause (MiniSat's recursive form, every removed literal's reason a hint the checker replays): 3COL almost3reg-l040 takes 40.1 G instructions instead of 70.6 G.
Reviewed: d939451ba6ed68f0604628cfc22a79493e2e1e87bb03ee6f6e7676fa3f1711fe
Pushed: local b5c71965c3a9d487a199954901ae45a988e2b72f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
