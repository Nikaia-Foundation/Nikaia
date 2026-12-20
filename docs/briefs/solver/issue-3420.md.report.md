Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/nikaia.derived packages/logic/nikaia.lock
Commit: sv_sat: the clause arena stays one list, its literal reads checked (option b of #3420, measured)
Body: Supervisor decision on #3420: option (a) if the rod (callgrind) is not slower, else (b). Option (a) was built in full as a measurement (`lits` holding literals only, `heads` four words per clause: start, size, info, log id, a clause named by its header place; attach, watch, clause_id, assign, propagate, analyze, refute, carried, reduce, compact, rewatch rewritten), and the rod binaries were built before (98520361d8205f55, HEAD c719b5385) and after (e4d57f92c7eb3acc). Callgrind Ir per file, old / new / delta, answers the same in every row: tta_startup simple_startup_11nodes 1,379,844,108 / 1,381,110,818 / +1,266,710; simple_startup_15nodes 3,141,826,652 / 3,143,781,264 / +1,954,612; c_inference 30_30_82_6_sat 2,322,784,421 / 2,323,309,750 / +525,329; bofill SMT_random_LIA-ex11200_2600_100 673,469,481 / 673,132,541 / -336,940; RwMutex-PT-r0010w0100-RF-00 1,821,171,255 / 1,821,169,213 / -2,042; seeds unsat-cut_lemma_01_006 901,210,226 / 901,208,068 / -2,158; seeds sat-unbd-sage23 747,953,382 / 747,951,218 / -2,164. Sum +3,403,347 Ir (+0.03 %), slower on 3 of the 4 files where the SAT core does work (it is under 1 % of every rod file profiled: ring_2exp4 7.4M of 9.34G Ir self). The split is therefore not taken. (b) is built: the split was dropped, and `sv_sat.nika`'s header comment now says the arena mixes header words with literals, so a literal read out of it keeps its checked index into the per-variable lists ("a literal read from a mixed arena"), and that the split measured slower.
Fixes: #3420
Pushed: local 2bb9b4c01c860c9b0d34b7989871c27c2e4adab4
Tests: comment-only change; `lower-std` changed no lowered file; `cd packages/logic && nikaia build` re-recorded nikaia.derived/nikaia.lock; pre-push green. The split's answers matched HEAD's on the 7 callgrind files and the 50-file CI sample (`solver.nika run tests/solver/sample`, 50/50 solved on HEAD).
Gate: green
Deviation: the reason `nikaia check --bounds` prints for the 11 sites is unchanged (the generic "a value a call returns ..." / "a call's result ..."). The sorting "literal read from a mixed arena" is recorded in the source comment, not as a new reason text: a reason that tells a mixed-word list from others needs its own classifier in bounds_reasons.nika, which the decision did not order.
Found: none
Needs: none
Changelog: none
Issue: broke I7: the Found's cause (the arena mixes header words with literals, so no element bound can hold) is not marked traced or suspected; it held on reading `attach`, and a rod measurement settled the choice
Comment: #3420 Measured option (a), a split of the arena into `lits` and 4-word `heads`. Callgrind Ir old/new (answers equal): tta 11nodes +1,266,710; tta 15nodes +1,954,612; c_inference 30_30_82_6 +525,329; bofill ex11200 -336,940; RwMutex r0010w0100-RF-00 -2,042; cut_lemma_01_006 -2,158; unbd-sage23 -2,164; sum +3,403,347 (+0.03 %). Slower, so (b) is built: the 11 sites stay checked, and sv_sat.nika's header comment records the reason.
Friction: an interrupted session lost the background A/B and bounds runs mid-way; the rod binaries under target/solver-rod survived and the table was finished from them
Disk freed: the split's rod build target/solver-rod/e4d57f92c7eb3acc; target/nikaia-project-tests 720M, / 12G free
Reviewed: f9036076810688cd1ac0248b9b4155dd812ea0c20c78835ac9455d59ba49bd13
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
