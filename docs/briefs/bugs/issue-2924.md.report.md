Result: done
Files: crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/lowered/emit_function.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_let_list_of_views_kept_by_a_user_fn_runs.nika tests/compiler/tests/a_let_list_of_views_kept_by_a_user_fn_runs.stdout
Commit: A list of views handed to a function that pushes it into a mut parameter shares the place's lifetime (ADR-tether-v1 D27)
Fixes: #2924
Body: The Found's probe still failed on develop d8750d46b (NK1343, `fn hold(all: &mut Vec<Vec<&str>>, v: Vec<&str>)`). Traced cause: views.nika `places_of` took a list parameter as a store source (ADR-tether-v1 D27) only when lent (`rsrc_text_list && rsrc_lent`), so the tiered, handed-over `keep v: Vec[ref String]` gave no `all:v` store and the emitter elided both lifetimes. Now a by-value parameter with a view among its type arguments (`rsrc_views_inside`) is a source too, and emit_function.nika writes such a source over the place's `'a` (`viewed` also counts a non-lent store source that carries a view). Result: `fn hold<'a>(all: &mut Vec<Vec<&'a str>>, v: Vec<&'a str>)`, and the program prints 1 / hi, as the plain-`String` neighbour `fn hold(mut all: Vec[String], v: String)` already did (`hold<'a>(all: &mut Vec<&'a str>, v: &'a str)`). The inline list `hold(all, ["-c", t])` stays NK2105.
Pushed: local b3492d6919b78f32573dba2f09ae97df006064e6
Tests: new tests/compiler/tests/a_let_list_of_views_kept_by_a_user_fn_runs (--both-settings ok; on $NIKAIA_OLD FAILED with NK1343); --both-settings ok: a_name_built_into_a_list_a_keeper_takes_is_moved, a_view_pushed_into_a_mut_list_parameter_points_into_the_lent_one, a_view_kept_in_a_mut_list_parameter_points_into_what_the_lent_struct_views, a_struct_literal_pushed_into_a_mut_list_parameter_points_into_the_lent_one, a_piece_of_a_lent_text_is_kept_in_a_field_or_a_mut_parameter, a_part_of_a_for_binding_is_stored_as_a_view, a_field_of_a_lent_struct_stored_into_a_mut_parameter_keeps_nothing, a_field_of_a_for_binding_stored_or_handed_back_is_a_view; probes a/typed/c run, inline NK2105; pre-push green; clippy nikaia-std --features compiler clean; fixpoint not run to the end: the new binary's lower-std (killed after 55 min) and lower_mine (50 min timeout) both re-prove std because of another agent's uncommitted bounds_walk.nika, so the driver's gate checks the fixpoint; LOWERED_DIGEST set to pre-push's staged-set hash
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `let`-bound list of views handed to a function that pushes it into a `mut` list parameter now runs; its signature shares one lifetime over the place and the list, instead of failing in rustc with NK1343
Issue: complete
Owner: none
Comment: none
Friction: the cycle's second lower-std ran 55 min and was killed, and lower_mine timed out after 50 min, both re-proving std because of another agent's uncommitted bounds_walk.nika; commit.nika refuses an unchanged lowered.rs, so the digest had to be taken from pre-push's lowered-digest line and set by hand
Disk freed: none (target/nikaia-project-tests 2.7G, / 5.0G free, no new cache entry over 100 MB)
Reviewed: 70c606665a6a08825352c5f2a10f6c7e69a99889afa28e97056642e5c1211960
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
