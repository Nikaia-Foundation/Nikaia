Result: partial
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/compiler/grammar_types.nika crates/nikaia-std/src/compiler/lowered/grammar_types.rs crates/nikaia-std/src/compiler/node_numbers.nika crates/nikaia-std/src/compiler/lowered/node_numbers.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia/src/parser/mod.rs tests/compiler/tests/grammar_typed_rule_copies_type_their_own_actions.nika tests/compiler/tests/grammar_typed_rule_copies_type_their_own_actions.stdout
Commit: Each copy of a typed grammar rule gives its nodes ids of their own
Body: grammar_types_rule renumbers each copy (node_numbers_alts_again) and the parser gives each new id its template's span; the for-loop copy facts (copied_loop_bindings, copied_view_bindings) are keyed by id_of(iter), not span.start, so two copies no longer type each other's actions (ADR-grammar-typed-read-v2 D1, ADR-383 D4). nikaia.proofs is the book lower-std writes at this tree (fixpoint checked); HEAD's had grown by merge unions to 71093 lines.
Part: #2602
Changelog: Each copy of a grammar rule that takes types types its own actions: a Map arm copied for String and i64 values inserts each copy's own values.
Reviewed: 49e6bbc67ad134335374fb1a16f94f15d05df64f7d9d95859a613cfe3acc1643
Pushed: local 080a28ccca3d14e1379bfee3d6346ef0414583e6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
