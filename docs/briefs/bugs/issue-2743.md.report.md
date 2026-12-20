Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/a_failing_walk_ends_at_its_first_failure.nika tests/compiler/tests/a_failing_walk_ends_at_its_first_failure.stdout tests/compiler/tests/a_failing_step_over_a_failing_walk_hands_on_both.nika tests/compiler/tests/a_failing_step_over_a_failing_walk_hands_on_both.stdout
Commit: emit: every walk of a failing sequence fails at its first failure, and a step that fails over one hands both on
Body: emit_core_calls.nika: an end that hands back one value (count, sum, fold, any, all, find, find_map, position, last, max, min, min_by_key, max_by_key, nth, next, join, for_each) over a failing walk is shunted (map_while into a held failure, then Err or Ok); rev, enumerate, zip pass the Results through, take_while/skip_while keep an Err; a map, filter or for_each that fails over a failing walk matches the item and passes the walk's failure on through From::from. check_core_call_on.nika: such a step's thrown set joins the walk's set (ADR-loop-failure-v1 D1).
Fixes: #2743
Tests: both new tests failed on the unfixed binary ("can't be used yet" and "only one step of a chain can fail so far") and pass now at --both-settings; a_catch_around_a_bound_failing_walk_opens_its_set, a_catch_handles_a_walk_of_a_failing_sequence and seq_a_pausing_or_failing_walk_is_walked_and_chained pass; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A walk of a failing sequence fails at its first failure in every end (count, sum, fold, any, all, find, position, max, min, next, nth, join, for_each) and every pass-through step (enumerate, zip, rev, take_while, skip_while), and a map, filter or for_each that fails over such a walk hands on both error sets (ADR-loop-failure-v1 D1, #2743).
Issue: wrong I5: the issue's probe does not parse as written; rewritten in the form of a_catch_around_a_bound_failing_walk_opens_its_set.nika
Owner: none
Comment: none
Friction: pre-push adr-refs refused the archived ADR-025 citation the issue itself uses; the live record is ADR-loop-failure-v1 (D1 unchanged), which cost a re-lower cycle
Disk freed: none (cache 1.8G, 15G free of 252G; no new cache entry over 100 MB)
Reviewed: c525809653cfdb51554d7caa761efde622b5860bf94a3871c23d8f4d1093f555
Pushed: local fbf32d15fe4983849c290c3d87b1f71a86749ea2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
