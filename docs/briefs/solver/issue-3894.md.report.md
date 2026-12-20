Result: done
Files: docs/solver-workload.md
Commit: solver-workload §9: QF_LIA measured again, no file unknown (overflow)
Fixes: #3894
Body: Item 1 (compare --timeout 10 --files target/smtlib/qflia, develop e3c82e2d2, ours only: no z3/cvc5 here): 553 of 578 solved, 0 wrong, 0 unknown (overflow) (38 on 2026-11-20), 15 timeouts, 10 unknown. A tagged copy of packages/logic (every LgUnknown::Overflow exit printing its file:line) on the 25 unsolved files: no exit ends a file; the only one reached is sv_simplex `conflict`'s i64 lemma (sv_sx_lemma ?? overflow) in cut_lemmas/20-vars-cut_lemma_03_012 and seeds/sat-unbd-sage14, resumed in BigInt. So item 2 had no exit to carry. Eight of the 10 unknowns were the rod dying of a stack overflow at compare's case budget (SvSimplex::check recursed per split; red on develop in the package test "x = y, x + y - 2z = 1 ... branching alone runs out of cases" too): fixed in the earlier commit "logic: the simplex searches its branch-and-bound splits on a stack of frames, not by calling check again". Item 3 after it: 553 solved, 0 wrong, 0 overflow, 23 timeouts, 2 nec-smt unreadable; run --summary checked 192 certificates and 325 models; row and paragraph in §9.
Pushed: local f7f5416ebb222848e1488559272b18e2acecfb92
Tests: logic package 62 passed (whole, before the fix commit); new test "4096 nested splits end at the case budget without running the stack out" failed on the unfixed source (stack overflow); compare and run --summary as in Body; ledgers --check: packages/logic current, packages/logic/rod stale (the driver's refresh); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: branch-and-bound in the simplex no longer runs the stack out under a large case budget (it searched one nested call per split); QF_LIA measured again with no file left at unknown (overflow).
Issue: complete
Comment: #3893 QF_LIA on 2026-12-15 (0.0.1778, ours only): 553 of 578 solved, no file unknown (overflow) any more (#3894), 23 timeouts (6 SMPT, 1 c_inference, 1 cut_lemmas, 15 seeds: ten sat-unbd-sage, five unsat-cut_lemma) and 2 nec-smt files unreadable are what is left.
Friction: The run's own test build of packages/logic rewrites nikaia.lock with about 980 dependency lines and nikaia.proofs with about 1,500 changed lines for a one-file change; ledgers --check calls them current, so they went into the fix commit.
Disk freed: scratch copies of the repository removed; target/nikaia-project-tests 2.1G, / 36G free; no new cache entry over 100 MB
Reviewed: 7f7cff947f207badc27c90a24bbeddd56e286862cb9fcb12dcf17bfb502a7b6a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
