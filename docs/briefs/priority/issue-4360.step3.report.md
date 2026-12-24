Result: partial
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_references.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/types.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/types.nika tests/compiler/tests/a_clone_or_a_ref_the_program_needs_is_no_warning.nika tests/compiler/tests/a_clone_or_a_ref_the_program_needs_is_no_warning.stderr tests/compiler/tests/a_clone_or_a_ref_the_program_needs_is_no_warning.stdout tests/compiler/tests/a_text_moved_into_a_with_field_is_no_view.nika tests/compiler/tests/a_text_moved_into_a_with_field_is_no_view.stderr tests/compiler/tests/a_text_moved_into_a_with_field_is_no_view.stdout 
Commit: NK1350 and NK1261 no longer ask for a deletion the program is refused without, and a text given to a `with` field moves
Body: `nikaia fix` over the test programs wrote code the checker or rustc refuses, five shapes. NK1350 is silent on a clone handed to a `mut` parameter or changed by a method where the name was bound without `mut` (NK1139), on a `let` over a clone of a field its own body reads again (NK2105), and in one type's copy of a grammar rule, whose source another type shares (NK1104). NK1261 is silent on a text parameter that is an arm of an `if` or a `match`, or is handed to a function of the file that puts it in a `let mut` (NK1103, NK2105, NK2302). A buffer given whole to a field of a `with` moves there as into a struct literal: `field_origins` serves both; before, the name was held in the frame's keep and moved out of a view (NK1343). The compiler's last clones that hid this are deleted.
Part: #4360
Pushed: local 0343c0bb4765d94a628bc60f83eaa63a960b9ea3
Tests: a_clone_or_a_ref_the_program_needs_is_no_warning and a_text_moved_into_a_with_field_is_no_view, both FAILED on the before binary; lower-std fixpoint, clippy, fmt; pre-push expectations: 984 of 985 passed, the one red was a stale .stderr of the new test, emptied and rerun alone green; area-tests and walk-version skipped (no staged path in their areas)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK1350 and NK1261 no longer suggest a deletion that is then refused: a clone made to be changed, a copied field read again, a clone in a typed grammar rule, a lent text beside owned text in an `if` or `match`. A text moved into a field of a `with` no longer stops at NK1343.
Issue: complete
Friction: none
Reviewed: 7e39a046f64d3bdd05a3a60fa382bb03092f50bc6b844b8ae174ea89b4df2a68
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
