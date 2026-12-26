Result: done
Body: Already fixed on develop by "solver: the simplex ranks the entering variable by its column's size times its rows, keeps a column index and a backtrack log and reuses the rows a pivot frees, so the three c_inference files z3 solves are answered within 10 s (30 of 31)" (05a8857f6, Fixes #2401, a duplicate of this issue). Probe on HEAD b78d258c4 with target/fast/nikaia (built after HEAD's last crates/ commit), the three files taken from SMT-LIB/benchmark-submission-2024 @02e00a1a into target/smtlib/qflia/20231117-c_inference: `nikaia run scripts/solver.nika -- compare --files target/smtlib/qflia/20231117-c_inference` gives `40_40_11_5_unsat.smt2 [unsat] ours unsat 9361ms`, `40_40_78_15_sat.smt2 [sat] ours sat 5967ms`, `50_50_45_6_sat.smt2 [sat] ours sat 3833ms`, solved 3 wrong 0 timeout 0 (z3 not installed here; the issue's goal is within 10 s). Pinned by that commit's test packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count (expects `refuted 8039` on 30_30_18_15_sat; the rule before the fix gave 6615, as its comment records). No new commit.
Files: none
Pushed: none
Tests: `nikaia test --project packages/logic --filter a_c_inference` 2 passed (a_c_inference_entering_rule_takes_its_case_count, a_c_inference_query_is_refuted_with_its_model_checked); the compare probe above
Gate: green
Deviation: no new test built: the fixing commit's own package test pins the entering rule that made the three files solvable; a test on the issue's files would add 147-428 KB of benchmark to the repo and take 4-9 s each, with 40_40_11_5 at 9.4 s, close to the limit
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #2401 The same three c_inference files were filed again as #2398; on HEAD b78d258c4 compare gives 40_40_11_5_unsat 9361ms, 40_40_78_15_sat 5967ms, 50_50_45_6_sat 3833ms, all within 10 s. 40_40_11_5 is still near the limit
Friction: compare refuses a directory outside the checkout ("is not below the directory it runs in"), and the files are not at benchmark-submission-2023, which the c_inference family date suggests: they are in benchmark-submission-2024 (non-incremental/QF_LIA/20231117-c_inference). A partial clone (`--filter=blob:none`) plus `git show` fetched them in seconds
Disk freed: removed my target/smtlib and scratch clones; target/nikaia-project-tests 1.8G, / 13G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: accepted; "QF_LIA 20231117-c_inference: 3 files z3 solves run ours to the 10 s limit" (#2398) is already fixed on develop by 05a8857f6 (its message says Fixes #2401, a duplicate); the three files run in 9361/5967/3833 ms and are pinned by packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count; no new commit.
