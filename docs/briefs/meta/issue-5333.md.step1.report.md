Result: partial
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/lowered/rebuild_trees.rs tests/compiler/tests/a_list_of_views_beside_a_struct_of_views_is_lent_for_the_call.nika tests/compiler/tests/a_list_of_views_beside_a_struct_of_views_is_lent_for_the_call.stdout
Commit: A list of views beside another parameter is lent for the call alone
Body: A function that hands on elements of a list of views was written `leaves: &'r [&'r Leaf]` once a struct holding a view stood beside the list, so a temporary list drew NK1343 "temporary value dropped while borrowed". The single source of a result now takes the form the two-source case has: `leaves: &[&'r Leaf]`. Needed by the fix for #5333.
Part: #5333
Gate: green
Changelog: none
Reviewed: a3b6923398e3c69e0d8d692df902f6c4099504e835390def35817cf7e2e364f1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
