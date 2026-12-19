Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/assign_view_of_a_copy.nika tests/compiler/tests/assign_view_of_a_copy.stdout
Commit: A view of a value that copies, assigned to a binding of that value, is copied out as at a typed let (ADR-387 D1)
Body: `o = k` with `k: ref Range` (a struct of i64) drew NK1105 while `let o: Range = k` ran: the plain assignment in check_core_stmt.nika called expect_type directly, skipping the `a_view_copied_out` acceptance expect_kept gives the `let` (traced). It now asks a_view_copied_out first, which records copied_views so the emitter writes `*k`; covers a plain local, a `Range?` local and a field target; a struct with a String field still draws NK1105.
Fixes: #2509
Tests: new assign_view_of_a_copy (both settings) passes, failed on $NIKAIA_OLD with NK1105 x3; NK1105 .stderr tests and a_copy_view_is_copied_where_the_value_is_wanted green; lower-std fixpoint stable; clippy green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Assigning a view of a value that copies (a struct of numbers through `ref`) to a binding that holds the value copies it, as `let o: T = k` already did (ADR-387 D1, #2509)
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; cache target/nikaia-project-tests 3.0G, disk 7.3G free, no new cache entry over 100 MB
Reviewed: aa7de962e851ea5b5c9d4a74b7a31fafd09b18fdb734ed412cfeef7111420c03
Pushed: local 40589c6b38fac53549dbf50356f653ba8d43ee7f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
