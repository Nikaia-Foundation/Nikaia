Result: done
Files: crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs crates/nikaia-std/src/compiler/lowered/emit_keeps.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs tests/compiler/tests/a_tuple_read_through_an_optional_chain_is_handed_back.nika tests/compiler/tests/a_tuple_read_through_an_optional_chain_is_handed_back.stdout tests/compiler/tests/a_tuple_read_through_an_optional_chain_is_handed_back.stderr tests/compiler/tests/a_get_through_an_optional_chain_copies_its_number_out.nika tests/compiler/tests/a_get_through_an_optional_chain_copies_its_number_out.stdout tests/compiler/tests/a_get_through_an_optional_chain_copies_its_number_out.stderr
Commit: A get reached through ?. is a map or list read: copies out a value that copies
Body: The checker now treats `x?.get(k)` as the read `x.get(k)` is: check_core_expr_a_map_read takes a SafeMethod `get`, check_core_method_walked marks map_gets/list_gets/read_a_map on the safe path, and check_core_stmt copies a value that copies out at a `let` of it (typed or untyped). emit_core_places drops the parentheses around a `?.` link's inner `match` (rustc warned unused_parens on `v?.get(0)?.clone()`; std's lowered `match (match ...)` became `match match ...`). emit_stmt_held_place loses its `?.clone()` workaround.
Fixes: #2845
Tests: both new tests failed on the unfixed compiler ($NIKAIA_OLD, "rustc failed, not a refusal") and pass with --both-settings; 113 touched tests (every test with `?.get(` or two chained `?.` method links) 110 passed, then drive_cleanup and lowered_digest_names_its_set, red only because the lower-std cycle was running alongside, passed on a rerun; the 2 tests with a `let` of `?.get` pass; lower-std fixpoint holds (same lowered diff md5 after a rebuild); clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `get` reached through `?.` copies out a value that copies where a `T?` of its own is wanted, in a `return` and in a typed or untyped `let` (`v?.get(0)` for an `(i64, bool)?` or an `i64?`). A value that does not copy is refused with NK1102 ("write `?.clone()`") instead of NK1343, and a `?.` link after another `?.` link no longer draws rustc's unused_parens warning.
Issue: complete, but the suspected cause was too narrow: the plain `i64` element, a `Vec?` receiver and the `let`-bound forms failed too, because a `?.get` link was never marked as a map or list read
Owner: none
Friction: the touched-test run in the foreground was killed (exit 137) and the run was interrupted, so it was run again in the background
Disk freed: 0 (5.3G free, above 3G); target/nikaia-project-tests 3.7G; new entries over 100 MB: rust-library-splice/b4784e49 803 MB, rust-library-user/b4784e49 865 MB
Reviewed: 3e2184b240969e0b54351d5eb272107f999a4168b77bc9c4ce3dd2e5319b3c6d
Pushed: local 700def4b1a27dfa74050d11ee85f25d848f76189
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
