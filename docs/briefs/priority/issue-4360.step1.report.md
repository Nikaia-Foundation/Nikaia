Result: partial
Files: crates/nikaia-compiler/src/bounds_basic.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_basic.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/types.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/types.nika tests/compiler/tests/a_map_read_handed_back_as_a_text_view_option_is_lowered.stderr tests/compiler/tests/a_view_handed_back_is_never_offered_ref.stderr tests/compiler/tests/views_fn_type_from_is_accepted.stderr tests/compiler/tests/views_result_source_dangle.stderr tests/compiler/tests/views_trait_ref_result_is_not_warned.stderr tests/compiler/tests/a_name_bound_again_is_not_lent.nika tests/compiler/tests/a_name_bound_again_is_not_lent.stderr tests/compiler/tests/a_name_bound_again_is_not_lent.stdout tests/compiler/tests/ref_that_changes_the_meaning_is_no_warning.nika tests/compiler/tests/ref_that_changes_the_meaning_is_no_warning.stderr tests/compiler/tests/ref_that_changes_the_meaning_is_no_warning.stdout 
Commit: NK1261 is silent where the ref on text says something, and a name bound again is not the lent one before it
Body: Found by the sweep of #4360. NK1261 told the author to delete a ref whose deletion NK1104, NK1131, NK1167, NK2105 or NK1102 then refused: now it fires on a result only where every way out is a literal, null, a text parameter or a field or element of a lent parameter, on a parameter only where its name is not bound again nor given to a let mut, and not on a field of a type a comptime holds. And lent_lets knew a name by its frame's depth, so a second `let t = xs[k].clone()` after a first `let t = xs[k]` in a loop beside it was refused NK2106; a frame's end and a later let now end the entry. WALK_VERSION 10.7: Seek gains one question, no walk changes.
Part: #4360
Pushed: local 1bdda0e36e5c69d9634e9aa0f9ba6c752ab7e6c6
Tests: a_name_bound_again_is_not_lent and ref_that_changes_the_meaning_is_no_warning (both fail on the unfixed compiler); expectations step of pre-push green; four .stderr lose only NK1261 results
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK1261 no longer calls a `ref` on text redundant where deleting it changes what the program means; a name bound again after a `let` over a place owns what it holds (no false NK2106).
Issue: complete
Friction: none
Reviewed: 025a852adf9297103744cb20462abbe16cdf11573e6fb779368b4de85abf4c01
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
