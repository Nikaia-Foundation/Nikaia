Result: done
Files: packages/logic/tests/a_later_bigint_stage_has_its_own_budget.nika packages/logic/tests/a_later_bigint_stage_has_its_own_budget.stdout packages/logic/tests/smtlib/lasso_fig1_4piece.smt2
Commit: logic: pin LassoRanker Fig1 4-piece past the old whole-query big_budget
Body: The fix landed under #3445, commit "logic: big_budget bounds each stage past i64, not the whole query" (big_enter sets big_work to 0), as the supervisor's decision here asks. On HEAD 5645cc981 the Found's file (taken from vik 27e1d991 corpus/QF_LRA/smt-lib, which carries the SMT-LIB 2025 file unchanged, status unsat) gives `run --stats --cases 131072`: `unknown (cases) 131072`, 29 overflows, no `unknown (overflow)`; `--cases 2000000 --timeout 0` gives `proved 777593`, certificate checked, 2 m 18 s wall, default big_budget 50,000,000. Plain `run` (the engine's default of about 1000 cases) gives `unknown (cases) 1042`; the rod's `compare` budget (2^40 cases, 10 s wall) runs out of time first. New package test `a_later_bigint_stage_has_its_own_budget` pins the file at 131,072 cases.
Fixes: #3443
Tests: new test passes on HEAD (about 50 s); with the reset `self.big_work = 0` in sv_simplex.nika big_enter taken out, it fails with `unknown (overflow) 100550`, 18 overflows (the Found's figure), source then restored; pre-push green.
Gate: green
Deviation: the issue's Done when says "unsat within the default budgets": the default case budget of `run` (about 1000 cases) proves nothing, so the pin uses 131,072 cases (ends at the case budget, not at an overflow) and the proof needs about 778,000 cases (2 m 18 s), too slow for a test.
Found: none
Needs: none
Changelog: none
Issue: broke I13: the fix had already landed under #3445 before this run, and the comment closed #3435 as the duplicate, not this issue; broke I5: "within the default budgets" names no budget, while the proof needs about 778,000 cases and `run`'s default is about 1000
Comment: none
Friction: target/smtlib was missing, and SOURCES.md names no source holding LassoRanker; the file was found only in epfl-lara/vik corpus/QF_LRA/smt-lib, after cloning three SMT-LIB submission repos for nothing
Disk freed: target/smtlib-3443 and the scratch clones removed; target/nikaia-project-tests 1.6G, / 34G free, no new cache entry over 100 MB
Reviewed: c491347d7a5fb122315922d2b3705b9946aaba72e0ff2bf4c6f0f3d2d80f4f5f
Pushed: local c72e4e190dd7afe59d8ea9d53f5c5930ba2db3c0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
