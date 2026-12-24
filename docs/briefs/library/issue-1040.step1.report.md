Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_leaves.nika crates/nikaia-compiler/src/emit_function_body.nika crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/emit_kinds.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_function_body.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_kinds.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/20-nikaia-advance.md tests/compiler/tests/grammar_an_action_returns_early.nika tests/compiler/tests/grammar_an_action_returns_early.stdout tests/compiler/tests/grammar_an_action_returns_early.stderr tests/compiler/tests/grammar_an_action_returns_the_wrong_type_is_refused.nika tests/compiler/tests/grammar_an_action_returns_the_wrong_type_is_refused.stderr tests/specification/EXPECTED.txt
Commit: grammar: `return` in an action ends it with the rule's value
Part: #1040
Changelog: `return e` in a grammar's action ends the action with the rule's value, and the parse goes on (Part II 10.1). A value returned where a function or a rule declares no result is refused by the checker (NK1104).

Reviewed: 8c6f4f4876306138469fb299882c7c89f797358489b376404ce7bfb9f64de6c2
Pushed: local 9d95fc95a4c779915f2b3080e00d4058b474e942
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
