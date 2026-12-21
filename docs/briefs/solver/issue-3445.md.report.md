Result: done
Files: packages/logic/src/sv_simplex.nika packages/logic/nikaia.derived packages/logic/nikaia.contracts packages/logic/nikaia.proofs
Commit: logic: big_budget bounds each stage past i64, not the whole query
Fixes: #3445
Body: `big_enter` sets `big_work` to 0, so `big_budget` (default 50,000,000) bounds each stage past i64 (each resume from i64), and the query as a whole stays bounded by its `cases`; the budget test stays in `big_feasible`. New package test `big_budget bounds each stage past i64, not the query` (sv_simplex.nika): the chain goes past i64 twice (stage 1 spends 14 plus 17 in the check that hands it back, stage 2 spends 20) under a budget of 40, and the second stage is refuted.
Tests: new test fails before the fix (stage 2 `unknown (overflow)`, work 51) and passes after; packages/logic `nikaia test` 61 passed; pre-push green. Fig1 4-piece (`scripts/solver.nika -- run --stats --cases 131072 target/smtlib/qflra/LassoRanker/SV-COMP-HarrisLalNoriRajamani-2010SAS-Fig1_true-termination.c_Iteration1_Lasso_4-pieceTemplate.smt2`, default budget): before (HEAD 0dfa2a7e6) `unknown (overflow) 36759`, 18 overflows; after `unknown (cases) 131072`, 205 overflows; after with `--timeout 900 --cases 1048576` `proved 340960`, certificate checked, 730 overflows (2026-12-07). The local LassoRanker set is that one file: solved 0 before, 0 at 131072 cases, 1 at 1048576 cases.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: the simplex's BigInt work budget bounds each stage past i64 instead of the whole query, so a later check is no longer answered `unknown (overflow)` because earlier, finished stages used up the budget (LassoRanker Fig1 4-piece is now proved).
Issue: complete
Friction: `scripts/solver.nika run` refuses a file reached through a symlink out of a `git archive` copy ("the name leaves the root it was given"); I copied the file in instead.
Disk freed: scratch git archive copy deleted; target/nikaia-project-tests 2.0G, disk 32G free of 252G, no new cache entry over 100 MB
Reviewed: 378b84e0224e898dde9a0d677b5582db2df0193e995cc7206eac4a786200d436
Pushed: local f92c457ad5f9727f9b2a3814a0d43601be114f78
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
