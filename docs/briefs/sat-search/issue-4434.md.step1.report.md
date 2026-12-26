Result: partial
Files: packages/logic/src/sv_sat.nika packages/logic/src/sv_dimacs.nika packages/logic/tests/a_sat_focused_mode_restarts_on_glue.nika packages/logic/tests/a_sat_focused_mode_restarts_on_glue.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.nika packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.nika packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_proof_log_is_held_to_its_step_limit.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout packages/logic/nikaia.derived packages/logic/nikaia.contracts packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: the SAT search takes turns between a focused mode (glue restarts) and a stable mode (reluctant doubling, target phases, rephasing)
Part: #4434
Changelog: The SAT core's search (`sv_sat.nika` `solve`) starts in a focused mode that restarts where the fast moving average of learned glue passes the slow one by 10 %, switches after 1000 conflicts to a stable mode that restarts by Luby in units of 1024 conflicts and decides by target phases, and then alternates, both modes of a round given the same propagation ticks; the stable mode rephases (original, inverted, best, flipped, best). The `stats:` line of `sv_dimacs_line*` gains `mode switches`, `stable restarts` and `rephases` (kissat's defaults, #4434).
Reviewed: 3fbc4f40032feaebef6ce10e91bf0a1109dbadcbf1ecff67f60f0338d53d8b8b
Pushed: local eacf3a6f9b8d6e4574737ebd99adb6efbc844f25
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdMobXXsAux3BCrrzj
