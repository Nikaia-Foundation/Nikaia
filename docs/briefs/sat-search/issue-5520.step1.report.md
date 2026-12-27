Result: partial
Files: tests/compiler/tests/known/a_field_of_a_lists_elements_is_proved_as_a_position.nika tests/compiler/tests/known/a_field_of_a_lists_elements_is_proved_as_a_position.stdout tests/compiler/tests/known/a_field_of_a_lists_elements_is_proved_as_a_position.bounds
Commit: known defect: a field of a list's elements keeps its check as a position (#5520)
Body: `self.value[w.blocker as i64]` over `items: Vec[W]` pushed under `l < self.value.len()` gives today `2 indexes, 0 proved` (lines 21 and 34 checked); it should give 2 proved, as `items: Vec[u32]` does (ADR-prover-found-facts-v1 D1, D2; ADR-prover-list-rules-v1 D4). Traced cause: `rules_candidates` (bounds_rules.nika) proposes `index` rules only for lists of whole numbers, and `derived_element_claims` (bounds_derived.nika) claims only for an index that is a variable read out of the list, not for its field.
Part: #5520
Tests: run with a fresh walk cache on the unfixed binary: fails, 0 of 2 proved
Gate: green
Reviewed: c46a06c7f797d9dd8d9998a9460800ea95858c03d0552c1a99da03c5982a59d4
Pushed: local 27f431f19ff5e8ab196f72d087bf2f275c520638
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
