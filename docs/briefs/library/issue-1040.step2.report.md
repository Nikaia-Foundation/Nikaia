Result: done
Files: crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/grammar_an_action_ends_in_a_view.nika tests/compiler/tests/grammar_an_action_ends_in_a_view.stdout tests/compiler/tests/grammar_an_action_ends_in_a_view.stderr
Commit: grammar: an action may end in `s.bytes` or, in a `String?` rule, a view
Fixes: #1040
Changelog: A grammar action may end in the bytes of a text where its rule returns `Bytes`, and in a view of the input where its rule returns `String?`, as a `return` there may.

Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
