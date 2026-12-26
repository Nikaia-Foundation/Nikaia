Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_function.rs tests/compiler/tests/a_field_of_a_mut_parameter_bound_and_kept_without_a_give_back_is_refused.nika tests/compiler/tests/a_field_of_a_mut_parameter_bound_and_kept_without_a_give_back_is_refused.stderr tests/compiler/tests/a_field_of_mut_self_bound_and_given_back_is_taken.nika tests/compiler/tests/a_field_of_mut_self_bound_and_given_back_is_taken.stdout tests/compiler/tests/a_field_of_mut_self_bound_and_kept_without_a_give_back_is_refused.nika tests/compiler/tests/a_field_of_mut_self_bound_and_kept_without_a_give_back_is_refused.stderr
Commit: A field of mut self or a mut parameter bound by a let whose name is kept is taken out and given back by assignment (ADR-views-v4 D23)
Body: check_core_stmt_let asks check_core_stmt_over_a_changing_part for a typeless one-name let over a field of mut self, a mut parameter or a let mut view: where the name is in flow.kept_names (check_function_kept_names: returned, stored into a non-local place, pushed/inserted) it hands the part over, so it is taken (taken_parts, std::mem::take/replace, NK2108 when not given back) and typed owned; where only read it is a view; NK1131 no longer fires on either. Keeping by a keeper-parameter call argument is not in kept_names yet.
Fixes: #1994
Tests: new a_field_of_mut_self_bound_and_given_back_is_taken, a_field_of_mut_self_bound_and_kept_without_a_give_back_is_refused, a_field_of_a_mut_parameter_bound_and_kept_without_a_give_back_is_refused pass --both-settings and fail on NIKAIA_OLD (NK1131/NK2305/NK1104/NK2108); 21 D18/D19 view tests --both-settings and 51 tests recording NK1131/NK2108/NK2305/NK1104 green; lower-std fixpoint; clippy nikaia-std; pre-push green
Gate: green
Deviation: a name kept only by handing it to a keep parameter (f(name)) is not counted as kept, so such a let stays a view; the issue's probes do not need it
Found: none
Needs: none
Changelog: A let over a field of mut self or a mut parameter takes it when the name is kept: `let text = self.out; self.out = String(); return text` compiles to std::mem::take; a let whose name is only read views the field instead of drawing NK1131
Issue: met I1-I13
Friction: a debug finding pushed by the checker made lower-std stop at packages/json before rewriting the compiler's lowered file, so the debug line had to be removed from the lowered .rs by hand
Reviewed: 8123581903317b50d46d1b5ec7079e7b30c64c9018e08855cebe2da6d61b7ef1
Pushed: local 7fe501f0ffcdaafc4b730cee7bbb9dd22e03a23b
Disk freed: none (cache 560M kept, 19G free of 252G; no new entry over 100 MB)
Attribution: Claude Opus 5.5
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
