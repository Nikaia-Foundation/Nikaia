Result: partial
Files: tests/compiler/tests/known/a_change_through_a_let_mut_of_a_place_that_is_not_mut_is_refused.nika tests/compiler/tests/known/a_change_through_a_let_mut_of_a_place_that_is_not_mut_is_refused.stderr tests/compiler/tests/known/a_method_without_mut_self_does_not_change_self.nika tests/compiler/tests/known/a_method_without_mut_self_does_not_change_self.stderr tests/compiler/tests/known/an_element_moved_out_through_a_fallback_is_refused.nika tests/compiler/tests/known/an_element_moved_out_through_a_fallback_is_refused.stderr tests/compiler/tests/known/a_let_mut_past_a_block_that_jumps_changes_the_place.nika tests/compiler/tests/known/a_let_mut_past_a_block_that_jumps_changes_the_place.stdout
Commit: tests: known defects, a change through a read-only `let mut` view, of `self` without `mut`, and an element moved out through `??` (#3883)
Part: #3883
Changelog: none
Reviewed: de50e365ab2dc782fdeb802e2a015c6371bcbe8601f7312ac7fa94df65537551
Pushed: local 656e3e6225dbe757978085e355bd22891843294b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
