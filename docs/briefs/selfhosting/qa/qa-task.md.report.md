Result: done
Files: tests/compiler/tests/grammar_move_leaves_no_rule_behind.nika tests/compiler/tests/grammar_move_leaves_no_rule_behind.stdout crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/parser_compare.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/parser_compare.rs
Commit: b78c1a7a (grammar-move test expectation), 431e4135 (unproved guards)
Body: eeb9a8188e added next_stmt to the Nikaia grammar and replaced three refusals' fail words with NK markers, so the test's expectation was re-recorded; the 4 new unproved indexes (3 from 3de052d8b3, 1 from eeb9a8188e) are guarded.
Pushed: local 431e4135
Tests: filters grammar_move_leaves 1, parser_grammar_ 9, a_parse_error 2, a_catch_arm 2 pass; unproved --check current in all three packages; clippy and pre-push green (expectations 1087 green)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the walk learns no bound from a `for` over `(0..<list.len()).rev()`, so its indexes need a hand-written guard (seen in check_core_flow_retype_error; not probed on its own)
Disk freed: none (test cache 85M, disk 36G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
