Result: done
Files: crates/nikaia-compiler/src/check_host.nika crates/nikaia-compiler/src/check_kinds.nika crates/nikaia-compiler/src/check_literals.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_host.rs crates/nikaia-compiler/src/lowered/check_kinds.rs crates/nikaia-compiler/src/lowered/check_literals.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_folded_index_past_the_end_is_nk1244.nika tests/compiler/tests/a_folded_index_past_the_end_is_nk1244.stderr tests/compiler/tests/a_bound_not_above_zero_is_refused.nika tests/compiler/tests/a_bound_not_above_zero_is_refused.stderr
Commit: A folded index past the end stops with NK1244; a build-time bound of 0 or below is NK1102
Body: ADR-321 D17 and D18. `a_build_time_index_is_not_there` is gone; the checker's fold reports through `a_build_time_run_that_stopped_at` with the run's words, also for a negative index (`XS[-1]`: the index is -1, as nikaia_std::index says it) and for a parameter default. `steps`/`ram` at or below 0, also through a constant, say "takes a number above 0" and run nothing.
Fixes: #525
Tests: both new programs pass and fail on $NIKAIA_OLD (NK1165; NK1152 and the wrong NK1102 sentence); `it` build_time and comptime 100 passed; clippy clean; lower-std at its fixpoint; pre-push green with expectations (1101 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `comptime Y = XS[7]` past the end of an array is now NK1244 in the words the program would stop with; NK1165 is retired. `comptime(steps: -5)` and `comptime(ram: 0)` are refused with NK1102, which says the bound has to be above 0.
Issue: complete
Friction: none
Disk freed: 0; target/nikaia-project-tests 2.9G, 32G free, no new cache entry over 100 MB
Reviewed: b4c051869ddcf1592b91c4c4f71343d4d5134d39b7cfc7e770c4c0706701e007
Pushed: local d31e3ccaa8963ac8c392570094d5dca6efee5f56
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
