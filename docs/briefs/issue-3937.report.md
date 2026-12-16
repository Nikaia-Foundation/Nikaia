Result: done
Pushed: local 6fc70477c7217e50d97f778ebec0a949c33fa7ab
Gate: green
Tests: tests/compiler cut_in_two_of_a_call --both-settings ok (failed on the unfixed compiler: three NK1343, lines 10, 12, 15); touched programs ok --both-settings: a_get_through_an_optional_chain_copies_its_number_out, a_safe_field_after_a_maps_get_is_lent_not_moved, a_method_hands_back_a_nullable_field_of_self, a_found_position_cuts_the_text_it_was_found_in, a_change_after_a_cut_of_the_local_is_refused, a_list_of_structs_of_views_that_drops_entries_is_held, a_boxed_field_of_its_own_value_handed_over_leaves_its_box, a_text_search_takes_a_scalar_needle; lower-std fixpoint (second run unchanged); cargo fmt, clippy -D warnings, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A cut in two of a call's result keeps the result alive: `let (a, _) = shown(1).split_once("\n") ?? ("", "")`, `let p = f().split_once(..)` and `f().rsplit_once(..)?.0 ?? ""` bound the call first, as `f().trim()` did, instead of drawing NK1343 (temporary dropped while borrowed).
Issue: fits I1-I13; Cause unknown was right to say so: traced to emit_core_hold_chain_base (emit_core_reads.nika), which held a call's result only under text's VIEWS methods, not under cuts_in_two (split_once, rsplit_once, split_at), and did not pass through a `?.` field
Friction: none
Body: emit_core_hold_chain_base now treats cuts_in_two methods as views of their receiver and walks Expr::SafeField like Expr::Field, so the call under the cut is bound to __nikaia_held_N before the statement; the checker needs no change
Files: crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/cut_in_two_of_a_call.nika tests/compiler/tests/cut_in_two_of_a_call.stdout
Commit: A cut in two of a call's result holds the call for the statement
Fixes: #3937
Reviewed: 7f67f6bb1dd128fec483461ee1ef0963fd5e34910b0baa40cac6e379f5f7b0a0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
