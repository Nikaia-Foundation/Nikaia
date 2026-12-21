Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_rod_line.nika packages/logic/tests/a_sat_minimises_learned_clauses.nika packages/logic/tests/a_sat_minimises_learned_clauses.stdout packages/logic/tests/a_sat_proof_log_is_held_to_its_step_limit.stdout packages/logic/tests/xor_a_component_that_does_not_propagate_is_switched_off.stdout packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/tests/xor_parity_in_clauses_is_gathered.stdout packages/logic/tests/xor_variables_in_two_xors_are_concatenated.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: learned-clause minimization caches failed walks (poison), stops 1000 reasons deep, and counts its literals
Part: #4436
Changelog: The SAT core's recursive learned-clause minimization marks the variables of a failed walk `poison` so later walks stop there, limits a walk to 1000 reasons, counts learned and minimized literals on the DIMACS stats line, and takes `minimize=0` in the rod's `xor` settings.
Reviewed: 8468858d0792955c951480946d5ca96b29631f1f335b315d3eb2ea3f7a2aee82
Pushed: local 2d1262b2bd4f41253cd5203198a3396ec7b07fe2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
