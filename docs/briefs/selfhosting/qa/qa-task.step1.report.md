Result: done
Files: tests/compiler/tests/grammar_move_leaves_no_rule_behind.nika tests/compiler/tests/grammar_move_leaves_no_rule_behind.stdout
Commit: The grammar-move test expects the finding markers and no left-out next_stmt
Body: eeb9a8188e added next_stmt to the Nikaia grammar and replaced the fail words of NK1307, NK2112 and NK2115 with markers that parse_findings.nika words; parser_grammar_refuses_alike compares those words.
Gate: green
Reviewed: df42e4d95a3add13626216945a1adda86be4f0c449f6de937c4f885f9260cb03
Pushed: local b78c1a7a5a1a02df765dadeb84602ef0b4b5af9b
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
