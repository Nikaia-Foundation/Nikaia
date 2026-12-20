Result: partial
Files: packages/logic/src/sv_simplex.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: the simplex searches its branch-and-bound splits on a stack of frames, not by calling check again
Body: SvSimplex::check called itself once per nested split, bounded only by limit.cases: at compare's case budget (new:cases=1099511627776) the rod died of a stack overflow on 8 QF_LIA seeds/sat-unbd-sage* files (about 8,500 frames), and in the package's test build the 1024 nested splits of "x = y, x + y - 2z = 1 ... branching alone runs out of cases" already overflowed (red on develop). check now drives check_node (the old body up to the split, which it answers as its one lemma) over a Vec of SvBranch frames (split, side, level, refuted clauses); split_learned is the old learned clause. Same splits, same clauses, same log.
Part: #3894
Tests: logic test (whole package) 62 passed, the GCD test red on develop among them; new test "4096 nested splits end at the case budget without running the stack out" fails on the unfixed source with "thread 'main' has overflowed its stack"; pre-push green
Gate: green
Reviewed: 30006778c2a03f1dd876f984460b75d84a136ef1c88cb30fb7130064f1b6f004
Pushed: local aec4fc4bae093d657431306b8b9b921ac413a02b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
