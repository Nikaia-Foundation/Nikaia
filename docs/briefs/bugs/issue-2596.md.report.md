Result: done
Files: tests/compiler/tests/async_one_reader_lends_the_value.nika tests/compiler/tests/async_one_reader_lends_the_value.stdout tests/compiler/tests/async_diamond_lends_every_read.nika tests/compiler/tests/async_diamond_lends_every_read.stdout
Commit: tests: a pending value one task lends, and every reader of a diamond that lends it, read the one value (ADR-async-v6 D8)
Body: develop fixed both shapes between d90e57647 (NK1343) and 0624ad789 (prints hi), while this run was paused; my two compiler fixes (lone reader made shared in check_core_stmt.nika, a lent_reads guard on emit_core_args.nika's shared-read shortcut) became redundant and were taken back out; only the regression tests are committed: `let a = async load(); let b = async keep(a); println(b)` prints hi, and three keep readers print hi hi hi
Fixes: #2596
Pushed: local ae6ddeadbb43b07202c2d341a31ebfa36ce50d40
Tests: both new tests fail with NK1343 on target/bins/d90e576472f9 and pass with --both-settings on the HEAD binary 0624ad789; filter async 143 passed on the fast build before the revert
Gate: green
Deviation: no compiler change committed: HEAD already fixes the issue (fixing commit not bisected, between d90e57647 and 0624ad789)
Found: none
Needs: none
Changelog: Regression tests: an async value lent to one task, or to every reader of a diamond, reads the one value (ADR-async-v6 D8)
Issue: complete
Owner: none
Comment: #2596 already fixed on develop between d90e57647 and 0624ad789; this commit adds the issue's probe and a three-reader diamond as tests
Friction: the run was paused across develop merges that fixed the defect itself, so two fixes built and traced over about 10 cycles were thrown away
Disk freed: none (cache dir absent, 20G free of 252G on /), no cache entry over 100 MB created
Reviewed: f5ce6b7a3c04588ae1ebea2995c2e8c852be8e0e464323c20975b6a1f12df11b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-28: auto-accepted (Result/Deviation as written)
