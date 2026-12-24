Result: partial
Files: crates/nikaia-compiler/src/check_boundary.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_boundary.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_field_of_an_element_of_a_lent_list_is_handed_back_as_a_view.nika tests/compiler/tests/a_field_of_an_element_of_a_lent_list_is_handed_back_as_a_view.stdout tests/compiler/tests/a_return_after_a_null_choice_lends_the_field_it_hands_back.nika tests/compiler/tests/a_return_after_a_null_choice_lends_the_field_it_hands_back.stdout
Commit: A field read through a loan is handed back as a view in every form (#4656)
Body: Two forms a method over its own fields needs. (1) A field of an element of a lent list is a view of the list, so a function whose result is a view hands it back (NK1104 and NK1131 before). (2) `?? return self.target` hands back the field as the statement `return self.target` does: the loan of a `return` inside an expression is marked by its value, no longer by the position of the statement around it (NK1343 before, rustc's "consider borrowing").
Part: #4656
Pushed: local 2d08ea7051c2b80f6371f226620fbc74126107b6
Tests: a_field_of_an_element_of_a_lent_list_is_handed_back_as_a_view and a_return_after_a_null_choice_lends_the_field_it_hands_back pass at both settings, both fail on the unfixed compiler; it text_tiers, stored_views, sequences, function_types, handed_over, else_if: 150 passed (with fix 1)
Gate: green
Changelog: A field of an element of a lent list, and a field after `?? return`, are handed back as views.
Reviewed: 142b3e50faa5a6dcccc72e7ebf4a9dcc68ea798468c44b3bf250f37841620785
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
