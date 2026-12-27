Result: done
Files: crates/nikaia-std/src/compiler/types.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/types.rs tests/compiler/tests/a_pub_function_refuses_the_view_arm_of_a_let.stderr tests/compiler/tests/a_run_time_table_to_described_rust_is_refused.stdout tests/compiler/tests/a_trait_method_with_a_view_result_and_no_from_is_refused.stderr tests/compiler/tests/grammar_ref_on_a_word_rule_value_is_refused.stderr tests/compiler/tests/lsp_diagnostics.stdout tests/compiler/tests/pub_refuses_view_arm.stderr tests/compiler/tests/views_fn_type_from_is_accepted.stderr tests/compiler/tests/views_trait_ref_result_is_not_warned.stderr tests/compiler/tests/each_ref_string_parameter_is_its_own_warning.nika tests/compiler/tests/each_ref_string_parameter_is_its_own_warning.stderr tests/compiler/tests/each_ref_string_parameter_is_its_own_warning.stdout tests/compiler/tests/each_ref_word_parameter_is_its_own_refusal.nika tests/compiler/tests/each_ref_word_parameter_is_its_own_refusal.stderr
Commit: Each `ref` parameter, option and field is its own NK1261 / NK1257, labelled at its name
Body: NK1261 and NK1257 spanned the whole item and carried no label, so two declarations of one signature or struct printed the same and #2247's once-per-site filter dropped the second. `types.nika` now gives each a label at its own name (`declared_label`: the parameter's span for a parameter, the item's for an option, the field's for a field, a trait method's and a grammar rule's parameters too); a result, a `let` and a payload keep no label. `check_walked_once_per_site` is unchanged. The caret moves from the item to the name, so 8 recorded outputs were re-recorded (lsp_diagnostics' range moves to the name); a_trait_method_with_a_view_result_and_no_from_is_refused now shows the two NK1261 warnings the filter had dropped.
Fixes: #2719
Pushed: local 93b0c51dbe5a1c778e1bc104d18241675466d1a1
Tests: new each_ref_string_parameter_is_its_own_warning (7 NK1261: 2 params + option, 2 fields, 2 trait params) and each_ref_word_parameter_is_its_own_refusal (2 NK1257) pass, both FAILED on $NIKAIA_OLD (4a4630c9a); the 16 tests/compiler programs naming NK1261/NK1257 plus a_finding_is_said_once_per_site pass (8 re-recorded); cargo test it text_views:: comptime_compiled:: dsl_parameters:: nullable:: project:: templates:: tethers:: 197 passed, ref_string_outside_the_c_boundary_is_a_warning included; lower-std fixpoint holds; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Two `ref String` (or `ref i64`) parameters, options or fields in one declaration are again warned (refused) each, the caret on the name: the finding once per site had merged them (#2719).
Issue: complete
Owner: none
Comment: none
Friction: the helper's first name `named` clashed with one in paths.nika (NK1148), one extra lower-std round
Disk freed: none (target/nikaia-project-tests 2.4G, / 9.4G free; new entries over 100 MB: rlib/df8bcfe6 1025 MB, rlib/af187e66 346 MB)
Reviewed: b40bb08438501df236d6f006551f421c5011af7adfc4b66da8af3caf1498e8d3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
