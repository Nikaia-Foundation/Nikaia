Result: partial
Partial: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/emit_pattern.nika crates/nikaia-std/src/compiler/lowered/emit_pattern.rs
Files: tests/compiler/tests/grammar_members_key_reads_a_label.nika tests/compiler/tests/grammar_members_key_reads_a_label.stdout
Commit: A members key called with values reads a label of its alternative
Body: members[S](Key(tag), ..) is written as rules of its own; the values of its key and separator now reach those rules as parameters, and a key that is a call is one item (k:Key(..), not k:(Key(..))), so k is bound (ADR-grammar-typed-read-v2 D3).
Part: #2602
Changelog: The key of `members[S](key, value, sep)` may be a rule called with values that read a label of the alternative.
Reviewed: aea1eb1e07ab55d6e1e31a3b888c0323b723b85fb93718ae0f95e58fbdfc5f28
Pushed: local b3668f563ba3ddc5a460aa84c726b0c73cc217c6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
