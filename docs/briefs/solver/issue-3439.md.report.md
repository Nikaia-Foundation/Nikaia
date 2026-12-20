Result: partial: the suspected cause is fixed and confirmed; the item left is the probe's unsat, which the default BigInt budget (a total over the whole query) still cuts off, past 36759 cases
Files: packages/logic/src/sv_simplex.nika packages/logic/tests/an_lra_pivot_past_i64_resumes_in_bigint.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered.rs
Commit: logic: past i64 the entering variable is scored as in i64, its coefficient's bits times its column's rows
Part: #3439
Body: SvSimplex.big_entering chose by the coefficient's bits alone; it now scores bits times the rows the column is in (counted over big_rows), ties to the shorter coefficient, as i64's `entering` does. Checked on the issue's Fig1 4-piece probe with the rod binaries (HEAD vs fix, direct `solver_rod`): new:cases=16384 gives HEAD `unknown (overflow) 9915` 3.2 s, fix `unknown (cases) 16384` 2.4 s; cases=131072,big_budget=5e9: HEAD 46.1 s, fix 29.5 s; cases=2000000,big_budget=5e10: HEAD `proved 453177` 198.5 s, fix `proved 340960` 89.8 s (2026-12-07, on d7431a481). A traced run of the fix shows the coefficients past i64 now at 63-68 bits (the issue measured 64-155 before). an_lra_pivot_past_i64_resumes_in_bigint re-recorded: its first query is proved in 24 cases, not 32.
Pushed: local 3c7ca9177c0c05958b5254a2148fb299f69aaed8
Tests: new package test "past i64 the entering variable is scored by its coefficient's bits times its rows" (sv_simplex.nika) fails on the unfixed big_entering (`sx.big_entering(0, true, false) is 1`) and passes with the fix; whole logic package 59/60 green, the one red was an_lra_pivot_past_i64_resumes_in_bigint (32 -> 24 cases, re-recorded, green); lower-std fixpoint holds (second run unchanged); clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: LassoRanker Fig1 4-piece still ends `unknown (overflow) 36759` with the BigInt choice fixed (`nikaia run scripts/solver.nika -- run --stats --cases 131072 target/smtlib/qflra/LassoRanker/SV-COMP-HarrisLalNoriRajamani-2010SAS-Fig1_true-termination.c_Iteration1_Lasso_4-pieceTemplate.smt2` gives `963 conflicts, 18 overflows, resumed in BigInt`, 5.5 s; z3 says unsat). A traced run shows 18 entries into BigInt and 17 hand-backs; the coefficients hover at 63-68 bits, so a stage runs up to 1449 pivots before it can hand back, and `big_work` (SvSimplex, a total for the whole query, never reset per check) passes `big_budget` 50,000,000 at the 18th entry. After that, all 773 later checks exit at big_feasible's budget test. With `new:cases=2000000,big_budget=50000000000` the file is `proved 340960` in 89.8 s. Whether `big_budget` should bound each check or stage instead of the whole query, or be raised, has no decision yet (no ADR names big_budget; it was set in "logic: an LRA simplex step past i64 resumes in BigInt, within a budget")
Needs: supervisor decision: whether `big_budget` bounds the whole query (as now) or each check or BigInt stage, or is raised
Changelog: logic: past i64 the simplex picks the entering variable as it does in i64, by the coefficient's size times the rows of its column; the LassoRanker Fig1 4-piece query no longer runs out of its BigInt budget within 16384 cases, and is proved twice as fast when the budget is raised
Issue: complete
Owner: none
Comment: none
Friction: `ls -t target/solver-rod/` to find the rod just built picks the wrong binary when a rebuild hits an existing key directory (its mtime is not touched); I timed a traced binary first and had to tell the binaries apart by their strings
Disk freed: none (target/nikaia-project-tests 2.0G, / 34G free; no new cache entry over 100 MB)
Reviewed: 20712ba7b77f7b7736042dfc31b656ca767519c67f09fa66d9cf8740b72ca563
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-07: accepted; the big_budget question decided by the supervisor (per BigInt stage) and filed as #3445.
