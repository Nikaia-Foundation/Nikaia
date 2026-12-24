Result: done
Files: crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/grammar_here_in_a_lexical_rule_consumes_nothing.nika tests/compiler/tests/grammar_here_in_a_lexical_rule_consumes_nothing.stdout tests/compiler/tests/grammar_here_in_a_lexical_rule_consumes_nothing.stderr
Commit: grammar `here` consumes nothing in a lexical rule: its template rule is upper case, so it skips no whitespace at its start
Body: emit_grammar.nika emit_here_rule: `here` lowered to the rule `__nikaia_here`, lower case, which winnow-grammar reads as syntactic and which skips whitespace at its start (winnow-grammar-model first_bytes.rs `rule`), so `until(" ") p:here " "` in an upper-case rule took the space and the literal failed (over text, Bytes and a stream; probe `rule W -> String = s:until(" ") p:here " "` over "ab cde f " printed `refused`, now `ab@2,cde@6,f@8`; Part II 10.8: `here` consumes nothing). Renamed NIKAIA_HERE (like NIKAIA_OWN_WS); in a syntactic caller the caller's skip between elements and the rule's own leading skip give the same positions as before (grammar_span_and_here_over_bytes unchanged). The compiler's parser_grammar relowers with the new name only.
Changelog: Grammars: `here` in an upper-case (lexical) rule no longer skips whitespace, so `until(" ") p:here " "` matches the space after it (Part II 10.8).
Part: #3485
Reviewed: 8e139d5f8ac5ab575662fb8769ae9981497757fdff0cddafeab503eacf0900e5
Pushed: local c94955b5e3690181eabcaeca5fc6bd0fdbce6d9d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
