Result: done
Files: crates/nikaia-std/src/compiler/check_core_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_flow.rs tests/compiler/tests/a_part_a_match_on_a_field_keeps_takes_the_field.nika tests/compiler/tests/a_part_a_match_on_a_field_keeps_takes_the_field.stderr tests/compiler/tests/a_part_a_match_on_a_field_reads_leaves_it_whole.nika tests/compiler/tests/a_part_a_match_on_a_field_reads_leaves_it_whole.stdout
Commit: check: a match on a field whose arm keeps a part takes the field, NK2105 on a later use of its owner, not a rustc partial-move error
Body: The issue's probe still failed on develop ee97e297b (NK1343 "use of partially moved value: `stmt`"). Traced cause: check_core_flow.nika check_core_flow_arm called check_core_flow_subject_taken only when the subject was a plain variable (check_core_flow_variable), so `match stmt.node` whose arm keeps `ty` (`let t = ty`) handed nothing over, while `let node = stmt.node` does (NK2105). The fix takes the subject's dotted path (dotted_path) where it is not a variable, and hands over that path (hands_over_path) with the matched type; the variable case is unchanged. The probe now gives NK2105 "You're using `stmt`, but `stmt.node` was taken apart by `match`" (Part II ownership, as for the `let` form). An arm that only reads its parts still lends them, and another field of the owner stays readable (second test).
Fixes: #3325
Tests: a_part_a_match_on_a_field_keeps_takes_the_field (NK1343 on $NIKAIA_OLD, NK2105 .stderr now) and a_part_a_match_on_a_field_reads_leaves_it_whole green --both-settings; tests/compiler --filter match 74/74, --filter first_last_past --filter a_tuple_ 45/45; it tuple_let:: 10/10; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `match` on a field whose arm keeps a part takes the field: using its owner afterwards is NK2105, as after `let node = stmt.node`, not a rustc error (NK1343).
Issue: complete
Friction: none
Disk freed: none (cache 1.9G, disk 5.0G free, no new entry over 100 MB)
Reviewed: 31c3e10669b12898e5df4f3514fb6d699c1fa2cc9fc896234e93968627a2faac
Pushed: local 5c898f8c0b4d52abe2eb18512c3a1b9a18942a0b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
