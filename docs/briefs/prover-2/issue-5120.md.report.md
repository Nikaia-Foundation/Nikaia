Result: done
Files: crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_expect.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_expect.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/10-nikaia-light.md docs/specification/30-nikaia-tooling.md docs/specification/adr/adr-118.md docs/specification/adr/adr-387.md packages/logic/nikaia.proofs tests/compiler/tests/a_copy_a_call_keeps_in_the_same_body_stays_a_value.nika tests/compiler/tests/a_copy_a_call_keeps_in_the_same_body_stays_a_value.stdout tests/compiler/tests/a_copying_struct_bound_by_a_let_is_kept_as_a_view.nika tests/compiler/tests/a_copying_struct_bound_by_a_let_is_kept_as_a_view.stdout tests/compiler/tests/a_tuple_arms_read_out_of_a_map_is_taken_apart.nika tests/compiler/tests/a_tuple_arms_read_out_of_a_map_is_taken_apart.stdout tests/compiler/tests/a_view_of_a_copying_struct_is_copied_into_a_with_and_a_list.nika tests/compiler/tests/a_view_of_a_copying_struct_is_copied_into_a_with_and_a_list.stdout tests/compiler/tests/a_with_on_a_part_of_a_tuple_of_views_is_refused.nika tests/compiler/tests/known/a_copying_struct_bound_by_a_let_is_kept_as_a_view.nika tests/compiler/tests/known/a_copying_struct_bound_by_a_let_is_kept_as_a_view.stdout
Commit: A copying struct bound by a let and kept as a view is the view of its place
Body: A struct of numbers bound by a `let`, a `for` or a tuple arm and put where a view of it is held is the view its place gives; a `with` on such a view, and a list of values it is put into, copy it (ADR-387 D1, amended 2026-12-25 by the supervisor as the plain extension of the copy rule), so `a_with_on_a_part_of_a_tuple_of_views_is_refused` now asks about a struct that does not copy. The note of what a task binds is a function of its own, `check_core_stmt_bound_in_a_task`: inside the grown `check_core_stmt_let` its index was no longer proved.
Fixes: #5120
Tests: a_with, a_view_of_a_cop, a_cop, a_tuple_arms, bound and task at both settings, after the merge with develop
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A copying struct bound by a `let` and kept as a view is the view of its place | `let one = all[i]` over a struct of numbers may be put into a `Vec[ref One]`; the name is the view the place gives, not a copy that dies first. A `with` on a view of a copying struct copies it.
Issue: complete
Reviewed: f5b74727d9c0731b48f76ca426012ebd6aec7758694a94678c0cedf5e40a574c
Pushed: local c9f993618f2640daea6d4c664176467f216b8a28
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
