Result: partial
Files: packages/logic/src/sv_sat.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_smt.nika packages/logic/tests/a_sat_minimises_learned_clauses.nika packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_proof_log_is_held_to_its_step_limit.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count.stdout packages/logic/tests/pseudo_boolean_cuts_through_clauses.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs tests/compiler/tests/solver_regress.stdout
Commit: logic: the SAT search minimises learned clauses recursively
Part: #4436
Changelog: The SAT core's conflict analysis (`sv_sat.nika` `analyze`) minimises the first-UIP clause recursively (kissat's `minimize`): a literal whose reason's other literals are in the clause, at level zero or dropped so themselves is dropped (depth 1000, abstract level filter, removable/poison marks cleared after; reasons of XOR rows and pseudo-Boolean constraints not followed), and the reasons of the dropped literals join the hints after the level-zero units, each after those it needs, so `sv_check` replays the log. The `stats:` line of `sv_dimacs_line*` gains `learned literals` and `minimised literals` (#4436).
Reviewed: dfd969129035b1aaaa611a664da619cd115328cd089c39ed23bf9a04a621729b
Pushed: local 8183e8629a1032012651b5aed1008cd91e0c4c39
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdMobXXsAux3BCrrzj
