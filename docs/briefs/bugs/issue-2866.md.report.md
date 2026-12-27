Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_crossings.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_crossings.rs tests/compiler/tests/a_pausing_cleanup_of_a_value_read_through_a_field_in_a_sync_function_is_nk2202.nika tests/compiler/tests/a_pausing_cleanup_of_a_value_read_through_a_field_in_a_sync_function_is_nk2202.stderr
Commit: A value whose cleanup may pause, made in a `sync` function to read a field or as a receiver the method lends, is NK2202
Body: The issue's probe still panicked on develop 700def4b1 ("a call the compiler proved cannot pause paused" in settle_after_sync of `make`); so did `Res { .. }.size()` (ref self) and `Res { .. }.count()` (a `self` method that does not keep it, lowered `&self`). Traced as the issue says: check_crossings_a_value_with_a_cleanup_made refused only ids in state.discarded, and a field base or a receiver never was. Fix: check_core_expr_a_made_base (check_core_expr.nika) puts a value-making base of `.field`/`?.field` into state.discarded; check_core_call_on_described (check_core_call_on.nika) refuses a value-making receiver whose method contract does not keep `self`, through the new check_crossings_a_value_with_a_cleanup_dies_here (check_crossings.nika), which cleanup_made now shares. Probe now: "error[NK2202]: `make` is `sync`, but the cleanup of `Res`, `Res::cleanup`, can pause." (ADR-297 D3). A `keep self` method's receiver (`Res { .. }.renamed()` returned) stays accepted.
Fixes: #2866
Tests: new program test a_pausing_cleanup_of_a_value_read_through_a_field_in_a_sync_function_is_nk2202 (4 NK2202, `built` accepted) green --both-settings, FAILED on $NIKAIA_OLD (700def4b1, accepts all four); nikaia test --filter cleanup 14 ok, nk2202 6 ok, settle 3 ok; lower-std fixpoint (second build a no-op); cargo clippy -p nikaia-std --features compiler -D warnings clean; cargo fmt; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A value whose cleanup may pause, made in a `sync` function only to read a field of it (`Res { .. }.name`) or to call a method that does not keep it (`Res { .. }.size()`), is now NK2202 at compile time instead of a run-time panic (ADR-297 D3).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.1G, / 6.6G free, no new cache entry over 100 MB)
Reviewed: ab14ce385f1405ab6721282d6c586465553a840262393efa186f7eca3a5a2fec
Pushed: local 92483ad25f9502c1f9b037c9ae24e24425a821be
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
