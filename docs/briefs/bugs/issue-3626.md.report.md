Result: done
Files: crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs tests/compiler/tests/known/a_parameter_shifted_right_by_a_literal_proposes_not_negative.nika tests/compiler/tests/known/a_parameter_shifted_right_by_a_literal_proposes_not_negative.stdout tests/compiler/tests/known/a_parameter_shifted_right_by_a_literal_proposes_not_negative.bounds tests/compiler/tests/a_parameter_shifted_right_by_a_literal_proposes_not_negative.nika tests/compiler/tests/a_parameter_shifted_right_by_a_literal_proposes_not_negative.stdout tests/compiler/tests/a_parameter_shifted_right_by_a_literal_proposes_not_negative.bounds tests/compiler/tests/a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds.bounds crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: Prover D11 proposes 0 <= x for a parameter shifted right by a positive literal
Body: den's division already lowers unsigned since "A private function's parameter every caller keeps at or above zero is never negative in its body" (the fix for #3634), pinned by tests/compiler/tests/a_parameter_every_caller_keeps_never_negative_divides_unsigned; check --bounds on spectral-norm lists no / 2 row and derives den: 0 <= i, 0 <= j. This run built the ADR's last shape, a right shift: derived_claims (bounds_derived.nika) now puts a parameter shifted right by a positive literal into the divided set; WALK_VERSION 11.0 -> 11.1 (proves more only); a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds.bounds gains the row derived var_of: 0 <= l. No std lowered file moved.
Fixes: #3626
Pushed: local cfe87184357cf9430b80fe85093a2140a451434b
Tests: known test failed on $NIKAIA_OLD (half row missing) and moved by nikaia test --known; the 10 .bounds tests with >> pass (one re-recorded); #3634's test pass; pre-push expectations: a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again red, red on $NIKAIA_OLD too (not mine); walk-version, fmt green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The prover derives that a parameter shifted right by a constant is not negative when every caller keeps it so, as it already did for a dividend.
Issue: broke I13: the Found's division shape was already fixed under #3634 two weeks before the decision comment, which the issue does not mention
Friction: none
Disk freed: none (cache 1.3G, disk 28G free, no new entry over 100 MB)
Reviewed: 51f389807f2289b2921edfa98d15dd62731507d6921690c53c97facfccdb48c2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
