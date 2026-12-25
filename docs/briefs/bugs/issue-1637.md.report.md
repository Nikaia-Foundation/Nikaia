Result: done
Files: crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/views.rs tests/compiler/tests/a_ref_field_leaves_its_owned_siblings_owned.nika tests/compiler/tests/a_ref_field_leaves_its_owned_siblings_owned.stdout tests/compiler/tests/a_ref_field_s_owned_sibling_refuses_a_lent_parameter.nika tests/compiler/tests/a_ref_field_s_owned_sibling_refuses_a_lent_parameter.stderr
Commit: views: a struct's field whose type holds no view owns a by-value parameter given to it whole, beside a `ref` field
Body: `rsrc_struct_fields` (views.nika) gave a struct literal's field the `!`/`=` sources of a parameter taken by value unless the field was plain text or a scalar; a field whose type holds no view (`!rsrc_type_holds_view`, not `either`) given such a parameter whole now drops them, as #1515 did for `String?` fields. Other sources (a lent parameter) stay, and a lent parameter given to the owned field stays NK1106.
Fixes: #1637
Pushed: local 41876da66fbf833d086756a0205b1615adb57824
Tests: new tests/compiler programs a_ref_field_leaves_its_owned_siblings_owned (literal, shorthand and `let`-bound forms; failed on the unfixed binary with NK2302 on all three) and a_ref_field_s_owned_sibling_refuses_a_lent_parameter (NK1106, both settings); `nikaia test --both-settings --filter field` 188 ok; `--filter keep` 121 ok; it views_handed_back/views_kept/stored_views/tethers/tether_keep/keeps/text_tiers/element_views/field_paths 182 ok; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: the three Rust tests Done when names (a_struct_literal_lends_a_parameter_of_any_type_into_a_view_field, ref_field_from_local, a_struct_literal_pushed_into_a_mut_list_parameter_points_into_the_lent_one) exist nowhere in the tree or its history; the field/keep program tests and the views it modules ran in their place
Found: none
Needs: none
Changelog: A struct with a `ref` field takes a by-value or `keep` parameter into an owned sibling field: the sibling owns it, and NK2302 no longer calls it a view (ADR-views-v4 D5).
Issue: broke I5: Done when names three tests that do not exist in the repository; wrong: ADR-353, cited in Why, has no file in docs/specification/adr/
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 557M, / 20G free; no new cache entry over 100 MB)
Reviewed: 9c391559fd1d0f1534ba809353e74141ba2e827108769bedc085d0ea7ac8472a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
