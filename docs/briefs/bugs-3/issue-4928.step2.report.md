Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-std/std.contracts tests/compiler/tests/an_or_insert_of_another_type_is_refused.nika tests/compiler/tests/an_or_insert_of_another_type_is_refused.stderr tests/compiler/tests/an_or_insert_through_a_field_expects_the_maps_value.nika tests/compiler/tests/an_or_insert_through_a_field_expects_the_maps_value.stdout
Commit: `or_insert` expects the map's value type, through a field too
Body: The contract of `Entry::or_insert` left the value open (`value: ?`), so `names.ids.entry(1).or_insert("a")` handed a literal where the map keeps text, and `or_insert(3)` into a map of text passed the checker; both were NK1343. It is `value: V` now, and a number is compared as `insert`'s value is.
Part: #4928
Tests: both new tests fail on /home/user/Nikaia/target/bins/511370524361/nikaia (NK1343)
Gate: green
Changelog: `or_insert` checks its value against the map's value type: text is built as the map's own through a field too, and a value of another type is refused with NK1102.
Reviewed: 569fa2e921f26a11a0dc3927b31ac46b46c299a681fd39bd0be600a753afa79c
Pushed: local f8908197bbf78413dcb0d9cc11f9eaf1abb700d9
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
