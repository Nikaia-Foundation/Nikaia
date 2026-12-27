Result: partial
Files: tests/compiler/tests/text_read_off_a_map_of_views_goes_into_a_text_field.nika tests/compiler/tests/text_read_off_a_map_of_views_goes_into_a_text_field.stdout tests/compiler/tests/known/text_read_off_a_map_of_views_goes_into_a_text_field.nika tests/compiler/tests/known/text_read_off_a_map_of_views_goes_into_a_text_field.stdout
Partial: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs
Commit: text tiers: text read out of a container of views is a view where the container was made empty or is lent
Body: A `String?` field was refused (NK1106) what a `ref String?` field takes. Three causes in text_tiers.nika: `views_a_temporary` took `collections::BTreeMap()` for a result whose text the statement drops, so text read by `get` or `first` out of the name bound to it counted as text of its own; `element_kinds` did not see through a `ref` container whose elements are declared `ref String`; and a field handed back did not take `m.get(k) ?? "-"` of a lent container as a view, as a result does (`handed_kinds`).
Part: #4608
Tests: the test failed before with NK1106 and NK1104
Gate: green
Reviewed: 0375204ecaac67ed4aa454db6b48fc083430dc6ed883e8e2e0e601ed0b11cfa3
Pushed: local cbf13fcb94f24efa6185dc75f652ad6acd6d0d0b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
