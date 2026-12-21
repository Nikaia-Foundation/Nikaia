Result: done
Files: packages/logic/src/sv_check.nika packages/logic/src/sv_check_tests.nika packages/logic/src/sv_simplex.nika packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: the proof checker's tests live in sv_check_tests.nika
Body: the sv_check_test_* helpers and the three test blocks (lines 968-1499) moved verbatim into a new package file sv_check_tests.nika (its own `use std::bigint`); sv_check.nika keeps every checker line unchanged and now has 966 lines; sv_simplex.nika's one comment naming the tests' file updated; ledgers derived/lock/proofs as the package build wrote them (contracts unchanged). Lowered output (crates/nikaia-compiler/src/lowered/logic, incl. new sv_check_tests.rs) left uncommitted for the driver's re-lower, as this pinned lane does; it also carries earlier stale sv_pb/sv_sat/... changes from committed sources.
Fixes: #4446
Pushed: local 274a70451aba27c55224a8430e3db3110925ff15
Tests: pinned `nikaia test` of packages/logic 126 passed 0 failed; the three tests ok as before (now src/sv_check_tests.nika:261, :308, :517); pre-push green (area-tests solver_ prover_); lower-std + fast build + lower-std clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (cache 569M, disk 37G free)
Reviewed: 981de2bfb9d8baa6a3325421744b7d2e33f6a783148342d8245f23bb853ae28f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
