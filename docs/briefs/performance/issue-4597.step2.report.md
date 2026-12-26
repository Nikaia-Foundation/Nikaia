Result: partial
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/adr/adr-279.md tests/compiler/tests/a_part_of_a_lists_element_behind_a_fallback_is_not_given_away.nika tests/compiler/tests/a_part_of_a_lists_element_behind_a_fallback_is_not_given_away.stderr tests/compiler/tests/a_part_of_a_lists_element_past_a_jump_is_bound.nika tests/compiler/tests/a_part_of_a_lists_element_past_a_jump_is_bound.stdout tests/compiler/tests/text_of_a_lists_element_behind_a_fallback_is_a_view.nika tests/compiler/tests/text_of_a_lists_element_behind_a_fallback_is_a_view.stdout
Commit: `xs[i].field ?? other` reads the text a list's element holds, and is NK1131 where it would move the field out (was NK1343)
Part: #4597
Tests: the three new programs; the filters coalesce, fallback, element, given, lent, past_a_jump, view
Gate: green
Changelog: `xs[i].field ?? "…"` is a view of the text the list keeps; any other field of a list's element that `??` would move out of the list is refused with NK1131 and a `.clone()` help instead of an internal compiler error.
Reviewed: f6ffc8754cc2703dadfea7b440e3a8314f8bb59a0de246a66122848b6dd1dfe7
Pushed: local 82b09dfc59ba590393f848a59977cd842685279a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
