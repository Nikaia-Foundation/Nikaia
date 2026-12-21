Result: done
Files: packages/logic/src/sv_simplex.nika packages/logic/src/sv_theory.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/tests/a_check_that_crosses_to_bigint_often_keeps_its_stack.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs tests/compiler/tests/solver_run.nika tests/compiler/tests/solver_run.stdout tests/compiler/tests/solver_run.budgets.txt tests/compiler/tests/solver_regress.nika tests/compiler/tests/solver_regress.stdout
Commit: logic: a theory check stops at its case share and the pre-pass and cut turns are charged what they spend; seeds that need more run under recorded budgets
Body: Each sv_smt_check sets the simplex a pivot stop at its share of the cases left (SvTh::stop_after); both feasible loops end Unknown(TooManyCases) there and SvBoth does not fall back to FM past it. The lineality pre-pass and the cut turns are charged their full work, not capped at their share. solver_run.budgets.txt lists the 32 seeds that no longer solve at 1024 (cut_lemma_02_005 solves at none up to 262144) with the smallest power of four that solves each; solver_run runs its tests/ lines (sage2 at 16384 pins its spend, 7722); solver_regress gives RwMutex-RF-00 4096 (3296 now, 2208 before).
Fixes: #4089
Tests: logic package 116/116 (pinned nikaia); tests/compiler solver_run solver_regress (re-recorded) solver_sample solver_targets solver_compare_reasons solver_compare_tsv ok; 67 seeds at 1024 solve 34, 0 wrong, under their listed budgets 66/67 (cut_lemma_02_005 none up to 262144); QF_LIA 10 s ours 574/581, 0 wrong (575 at issue-4234; Referendum-0500-RF now solved, RwMutex-r0010w0500-RC and SharedMemory-000050-RF time out at the 10 s edge) (target/research/issue-4089-qflia.txt)
Gate: green
Deviation: the budgets file lists 32 seeds under target/smtlib (not in the repository) besides the two tests/solver/exact copies; solver_run runs only the tests/ lines, so the target/ lines are a record, not a CI check
Found: none
Needs: none
Changelog: Solver: a theory check ends within its case share (#4089) | Every theory check, the lineality pre-pass and the cut turns stop at their share of the case budget and are charged what they spend; files that need more run with a larger `--cases`, listed with their budgets in tests/compiler/tests/solver_run.budgets.txt.
Issue: meets docs/issues.md; To build 3 names "unbd-sage and cut_lemma seed files" in the rod, but only two copies sit in tests/solver, the other 65 in target/smtlib (I4: the files a test can see were not named)
Friction: NK1308 flagged `cases`/`"./"+name` read from a file when pushed through a `Vec[Vec[String]]` or checked inside `&&`; only a flat Vec with `process::is_operand(cases)` as its own statement passed (4 turns)
Disk freed: scratch probe targets only; target/nikaia-project-tests 569M, / 42G free (40% used), no new cache entry over 100 MB
Reviewed: b3e9fe44a1d87ee65f0b1d44d7b7f6112b0e95493edd2eb97c6a1c6f3179b8df
Pushed: local 4ea4f60192ee9eac5dfec390c5bdd39ac258aef5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
