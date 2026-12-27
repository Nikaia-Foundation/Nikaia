Result: partial
Files: tests/compiler/tests/a_list_or_map_goes_into_a_field_by_the_shorthand.nika tests/compiler/tests/a_list_or_map_goes_into_a_field_by_the_shorthand.stdout tests/compiler/tests/known/a_list_or_map_goes_into_a_field_by_the_shorthand.nika tests/compiler/tests/known/a_list_or_map_goes_into_a_field_by_the_shorthand.stdout
Partial: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs
Commit: text tiers: a list or a map put into a field by the shorthand is linked to the field, as by its name written out
Body: `N { names }` handed `flow_value` no value, so the list or map was not linked to the field and kept views where the field holds text of its own (NK1106, or NK1343 where the map was lent before); `N { names: names }` was right.
Fixes: #4608
Tests: the test failed before with NK1106
Gate: green
Reviewed: e39fb0b0518ec3cf7cb9b438b388faf248bca73587691fd5b7a70475d99bd2b9
Pushed: local 1d54b5c5e47ab16efeb3196aabcdbaea52be9485
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
