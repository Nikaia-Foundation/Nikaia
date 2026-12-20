Result: partial
Partial: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered/emit_grammar.rs
Files: tests/compiler/tests/grammar_action_throws_inside_a_for.nika tests/compiler/tests/grammar_action_throws_inside_a_for.stdout
Commit: A throw inside a for, while, if or match of a grammar action fails the parse
Body: emit_action_can_fail looked at an action's top statements only, so a throw inside a loop or a branch was written into an action that could not fail (ADR-grammar-actions-v1 D3).
Part: #2602
Changelog: A `throw` inside a `for`, `while`, `if` or `match` of a grammar action fails the parse, as one at the top does.
Reviewed: f9c25c7422ba18fe49993d95cf46496c01c4f38edc0e55b99bc1f2ca454c3261
Pushed: local d03b5f9c0316adcbc95421d24f55f419fb216cdb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
