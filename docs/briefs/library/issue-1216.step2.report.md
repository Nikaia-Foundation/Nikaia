Result: partial
Files: docs/specification/20-nikaia-advance.md examples/calc/nikaia.derived examples/calc/nikaia.lock examples/calc/src/main.nika examples/json/nikaia.derived examples/json/nikaia.lock examples/json/src/main.nika guide/grammars.md tests/page-examples/EXPECTED.txt tests/compiler/tests/a_left_recursive_grammar_rule_groups_to_the_left.nika tests/compiler/tests/a_left_recursive_grammar_rule_groups_to_the_left.stdout
Commit: spec: a grammar rule may begin with itself and groups to the left (Part II 10.8)
Part: #1216
Gate: green
Changelog: Direct left recursion in a grammar is specified: `expr = a:expr "-" b:NUM | n:NUM` groups to the left.
Reviewed: bf542ce73e004b7760fefb98b276773cbd9243c105589e45b404c3bfd538c906
Pushed: local 9f3a75532f3429a08fdd6f7ded9359822995b929
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
