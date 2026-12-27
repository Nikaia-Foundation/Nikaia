Result: done
Files: docs/solver-research.md packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/src/sv_inproc.nika packages/logic/tests/a_sat_eliminates_by_gate_definitions.nika packages/logic/tests/a_sat_eliminates_by_gate_definitions.stdout packages/logic/tests/a_sat_rephases_in_stable_mode.stdout packages/logic/tests/a_sat_stable_mode_decides_by_target_phase.stdout packages/logic/tests/a_sat_walks_to_better_phases.stdout
Commit: Variable elimination adds at most two clauses per variable, not sixteen (#5111)
Body: Shuffled forms show influence-maximization/931621d9 and summle/6ef090a1 are chance (elimination is usually faster there); hamiltonian/22df1827 loses by the clause growth, 1.9 times the median conflicts, not 13. Bound 2 against 16: 25 against 23 solved on the 128 files as written (one run each; one of the 25 is oddball-weighing/296fd43e, whose proof was rejected by the defect of #5407 in that run and is accepted on HEAD for the same search), 79 against 76 of 136 on four new shuffles of 34 files, PAR-2 59.4 s against 61.6 s. That it gains is not shown (13 runs only with 2, 10 only with 16); polynomial-multiplication and termination-analysis lose. The original hamiltonian and influence-maximization files still time out at 60 s. Four program tests hold exact search figures and were blessed again; their answers are unchanged.
Fixes: #5111
Tests: whole `nikaia test` in packages/logic with the pin: 216 passed, 4 failed, all four on exact search figures; those four after --bless with --both-settings: 4 passed (the whole package was not run again after the bless); new test "the bound on added clauses stops at two" fails with the bound at 16 ([1, 2, 4, 8, 16, 16]) and passes at 2; NOT measured: the SMT benchmarks, which run the same rounds, and the 128-file sample again with the committed default (measured by a setting of an experimental copy)
Gate: green
Deviation: To build 2 varied the clause growth and the kind of elimination only; round timing, the occurrence bound and saved phases, scores and learned clauses were not varied, since the growth accounts for the one file that is harmed
Found: none
Needs: none
Changelog: The SAT search's variable elimination adds at most two clauses for a variable it removes, where it allowed sixteen.
Issue: wrong I7: the issue takes all three losses as harm by elimination; over shuffled forms two are chance and the third is 1.9 times the median conflicts, not 13
Friction: scripts/solver.nika does not check under the lane's pinned compiler (NK1343 at lines 2949 and 2953, "cannot return value referencing local variable"), it needs target/fast/nikaia; `solver.nika compare` refuses files and records outside its working directory, which cost one queue of runs
Reviewed: 9d7050503a58283201f8989ae8c14f73438c11f5859fd0d92cc9119924adc41c
Pushed: local 175b8ac7c8ef4aff03d1a628d82c5a86bddcb22a
Disk freed: /tmp/nk5111 removed; target/nikaia-project-tests 4.7G, 18G free on /; one new cache entry over 100 MB, build-time/4f5e82b2 (418 MB), whose run is unknown on the shared cache
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
Supervisor: 2026-12-26: auto-accepted (Result/Deviation as written)
