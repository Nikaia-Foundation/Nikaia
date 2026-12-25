Result: done
Files: docs/solver-research.md
Commit: solver-research: recursive minimisation of learned clauses on the SAT Competition 2025 sample, 24 solved against 25
Body: Step 1 ("logic: the SAT search minimises learned clauses recursively", Part of #4436, report issue-4436.step1.report.md) adds `minimise`/`follows`/`hint_reason` to `analyze` in packages/logic/src/sv_sat.nika: drops a literal whose reason's literals are in the clause, at level zero or removable (depth 1000, abstract level filter, removable/poison marks cleared after; XOR and pb reasons not followed), and puts the dropped literals' reasons into the hints (after the level-zero units, each after the reasons it needs, before the first-UIP chain), so sv_check's strict unit replay holds. The stats line gains `learned literals` and `minimised literals`. Figures re-recorded where the search path moved (answers unchanged): 9 package .stdout files, 4 unit tests in sv_sat.nika/sv_smt.nika, tests/compiler solver_regress (rings file 23879 -> 11096 work). The "reduced and compacted" unit test got reduce_first 20 / reduce_step 10 so it still compacts once (with 40/20 it no longer compacted). Step 2 records the compare run in docs/solver-research.md section 7: 24 solved (25 before), PAR-2 100.9 s (100.5), no wrong answer, highest peak 1914 MiB (2464).
Fixes: #4436
Pushed: local ff1d9e908b16dd423e1febaef4b0617d03960721
Tests: new packages/logic/tests/a_sat_minimises_learned_clauses (pigeonhole 7-into-6 unsat, random 3-SAT 100/426 seeds 2 and 5 unsat/sat, sv_check accepts; 1427/1052/146 literals dropped), which fails on HEAD's package ("no literal minimised", no counters); whole packages/logic test: 128 passed, 4 failed: a_bv_bit_atom_is_decided_by_the_sat_core, a_bv_equality_of_constants_is_answered, a_bv_sat_model_is_checked_by_words, a_bv_script_over_the_bound_is_unknown fail on a HEAD copy of the package too (red on develop, not touched); pre-push green incl. area-tests solver_/prover_ and warnings; compare --sat --timeout 60 --jobs 3 --files target/satcomp, ours only (KISSAT/CADICAL unset), against target/satcomp-4434.runs (eacf3a6f9).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The SAT core's conflict analysis (`sv_sat.nika` `analyze`) minimises each first-UIP clause recursively (kissat's `minimize`), with the dropped literals' reasons among the clause's hints so `sv_check` still replays the log; the `stats:` line of `sv_dimacs_line*` gains `learned literals` and `minimised literals`. On the SAT Competition 2025 sample: 24 solved against 25, PAR-2 unchanged within noise, highest memory peak 1914 MiB against 2464 (#4436).
Issue: wrong I7: the issue says analyze is at line 530; it is at line 596 after #4434's mode-switch commit; broke I5: "fewer learned literals than before" gives no reference figure, and since minimisation changes the search path a before/after total compares two different searches; the test shows the per-run count of dropped literals instead; rules-gap: the driver comment "waits for #4434" conflicts with the body's "no longer waits for the mode switch (#4434)", and the builder rules read either one as a dependency
Comment: #4074 Recursive clause minimisation (#4436) landed: 24 of the 128-file sample solved against 25 before, PAR-2 100.9 s against 100.5 s, highest memory peak 1914 MiB against 2464; three sat files gained and four lost (one unsat near the limit), see docs/solver-research.md section 7.
Friction: none
Disk freed: scratch HEAD copy and target/sat-4436 deleted; target/nikaia-project-tests not present (du empty), / 53G free of 252G; no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdMobXXsAux3BCrrzj
