Result: done
Files: crates/nikaia-compiler/src/emit_item.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs tests/compiler/tests/a_lower_case_comptime_warns_nothing.nika tests/compiler/tests/a_lower_case_comptime_warns_nothing.stderr tests/compiler/tests/a_lower_case_comptime_warns_nothing.stdout tests/compiler/tests/an_unrolled_return_warns_nothing.nika tests/compiler/tests/an_unrolled_return_warns_nothing.stderr tests/compiler/tests/an_unrolled_return_warns_nothing.stdout
Commit: A lower-case comptime draws no rustc naming warning
Body: The constant a `comptime` becomes carries `#[allow(non_upper_case_globals)]` when its name holds a lower-case letter, in a body and also at file level, which warned the same way. The braces warning of an unrolled `return` was already gone since b23f2b4b05 (Part of #1108); this commit adds its test only.
Fixes: #1110
Tests: a_lower_case_comptime_warns_nothing failed on $NIKAIA_OLD and passes now; an_unrolled_return_warns_nothing passes on both (no binary older than b23f2b4b05 was at hand for a fails-before run); nikaia test --filter comptime --filter unrolled --filter T_fields 58 passed; clippy exit 0; pre-push green with expectations (1099 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `comptime` with a lower-case name, in a function or at file level, no longer prints rustc's upper-case naming warning
Issue: wrong I7: item 2 no longer warned on HEAD, its fix is b23f2b4b05 of 2026-12-23, so only the test was left to build
Friction: none
Disk freed: none (tests cache 2.9G, disk 38G used and 32G free, no new cache entry over 100 MB)
Reviewed: cab606b04a4b653b1451c0607575a28c46bf586cc9285da16c8358afbe756efd
Pushed: local 2b3a946a127d15cc371a59c8e428d388ab98361a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
