Result: partial
Files: crates/nikaia-compiler/src/nikaia.unproved crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_struct_of_views_handed_back_through_a_second_name.nika tests/compiler/tests/known/a_struct_of_views_handed_back_through_a_second_name.stdout tests/compiler/tests/a_struct_of_views_handed_back_through_a_second_name.nika tests/compiler/tests/a_struct_of_views_handed_back_through_a_second_name.stdout tests/compiler/tests/a_struct_of_views_stored_through_a_second_name_is_still_kept.nika tests/compiler/tests/a_struct_of_views_stored_through_a_second_name_is_still_kept.stderr
Commit: A struct of views handed back through a second name, a branch or a field points into the parameters it views
Body: The walk of stores in `views.nika` took a struct literal bound by a `let` for a stored one as soon as its name was used whole anywhere but in a `return` of the same block (NK2302; expected by ADR-views-v5 D8). `whole_handed_back` now follows the name over the whole body: through names it is bound or assigned to, a return in a branch, a tail, a choice of an `if` or `match`, and a field of another literal, which is asked where it stands. A name that goes anywhere else (a call that keeps it, a `mut` parameter, a lambda's return) is refused as before. Probe 2 of the issue already printed `2`: 56a079a87b (#5433) fixed it.
Part: #5500
Changelog: A struct of views may be handed back through a second name, a branch or a field of another struct; it was refused with NK2302
Gate: green
Reviewed: b539de2848f92fe4029456ddbf8344b39e3c8c48d0c46cad7df3bc4303fbe5f1
Pushed: local 6dddf0c51e942b4ace2185dc66be549f1807fd8f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
