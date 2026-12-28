Result: done
Files: tests/compiler/tests/known/views_a_source_a_method_stored_is_watched.nika tests/compiler/tests/known/views_a_source_a_method_stored_is_watched.stderr tests/compiler/tests/known/views_a_source_a_method_stores_lives_as_long_as_the_list.nika tests/compiler/tests/known/views_a_source_a_method_stores_lives_as_long_as_the_list.stdout tests/compiler/tests/known/views_a_source_handed_on_to_a_call_that_stores_it_is_shared.nika tests/compiler/tests/known/views_a_source_handed_on_to_a_call_that_stores_it_is_shared.stdout tests/compiler/tests/known/views_a_traits_from_stores_into_a_field_of_both_kinds.nika tests/compiler/tests/known/views_a_traits_from_stores_into_a_field_of_both_kinds.stdout 
Commit: known defects: what a call stores into a `mut` argument is not seen through a method, a bound or a second function
Body: Four programs of ADR-views-v5 D32 that fail today: a parameter handed on to a call that stores a view of it (the probe of the issue), a trait's written `from` beside text of its own in the same field, a source made after the list a method stores it in, and a change of a value a method stored a view of.
Part: #3798
Changelog: none
Tests: each fails on $NIKAIA_OLD (NK1343, NK2105, NK2302, NK1106)
Gate: green
Reviewed: 96bb896ff8b1603fab5e6ae81686671be17ea27cc7c28a7b2e8952b448256531
Pushed: local ea814598ccb5ac52ca70bd7a1e8bbf0351095c33
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
