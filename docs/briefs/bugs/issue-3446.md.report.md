Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_reasons.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_reasons.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_counter_reason_names_only_a_loop_that_raises_the_binding_the_site_reads.bounds tests/compiler/tests/bounds_reason_groups.bounds tests/compiler/tests/a_value_taken_out_of_an_optional_keeps_its_facts_only_where_it_holds_one.bounds tests/compiler/tests/a_value_taken_out_of_an_optional_keeps_its_facts_only_where_it_holds_one.nika tests/compiler/tests/a_value_taken_out_of_an_optional_keeps_its_facts_only_where_it_holds_one.stdout
Commit: bounds walk: a value taken out of an optional keeps the facts of what it holds, and only where it holds one
Body: `x ?? return/continue/break` of a nullable name now reads as `x` and states `x.null# <= 0` after it (bounding_lin, bounding_left_present); a nullable call result's facts tying it to another number become `x.null# > 0 || fact` (bounding_held_only), because HEAD proved `let known: i64? = self.of.get(c); self.xs[known ?? 0]` with no guard and the lowered program segfaulted on an empty `xs` (exit 139); the same for `let o = pick(xs, k); xs[o ?? 0]`. WALK_VERSION goes 9.1 -> 10.0 (a soundness fix: a kept walk from the old binary still reported the unguarded site proved). The `??` reason no longer says "no decision yet". sv_simplex.rs gains one proof: `big_value(known ?? return null)`.
Fixes: #3446
Pushed: local cda009c84478294ae9d3218bb1bfae79650f0e5d
Tests: new test a_value_taken_out_of_an_optional_keeps_its_facts_only_where_it_holds_one passes with --both-settings; on the unfixed binary its .bounds differed (42 and 64 checked, 48 and 70 wrongly proved); bounds_reason_groups and a_counter_reason_... re-blessed (reason text only); a_map_value_held_under_a_nullable_name_keeps_its_bound unchanged; pre-push walk-version and area-tests green; expectations: 2 failures (let_moved_read_again, a_moving_field_taken_out_of_a_parameter_still_keeps_it), already red on HEAD 055a87d31's binary
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds: a value taken out of an optional with `??` keeps what is known of what the optional holds, after a `!= null` guard or as `x ?? return`, and no longer where the optional may be null (the unguarded `xs[known ?? 0]` was proved and could read past an empty list)
Issue: wrong I7: the issue's probe already gave `self.xs[v] proved` on develop (fixed by #2833's flag), so the suspected place (bounds_rules rules_read_base) was not the cause; what was left was the reason text, `x ?? return` of a name, and unsound unguarded facts
Owner: none
Comment: none
Friction: a walk kept in ~/.cache/nikaia/walks by an older binary of the same WALK_VERSION major hid the fix (report said proved, `--bounds-trace` said checked) until the major was raised; about 15 turns
Disk freed: none (project-tests cache 2.0G, / 30G free of 252G, no new entry over 100 MB)
Reviewed: 4250ee7a876224e5eaeb1d3bb6edfa8149daad65c14addb62a9f7b634c527bf2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
