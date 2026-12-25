Result: done
Files: crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/toml.rs tests/compiler/tests/grammar_members_twice_points_at_the_key.nika tests/compiler/tests/grammar_members_twice_points_at_the_key.stdout tests/compiler/tests/grammar_members_a_member_twice_fails.stdout
Commit: grammar: a members field given twice fails at the second key, not at the list's end
Body: emit_members_rules: `_one` binds the key's span (`k:Key @ __wg_at`) and yields `(start, piece)`; the double check in `__nikaia_members_N` throws a ParseError moved to that offset, and clears the context's `furthest` first, since a cut error is merged with what was recorded after it and the list's end (the `_more*` try, with its `also possible here` note) won by offset. Rule `_all`/`_more`/`_one` now return `(usize, piece)`. The compiler's own toml.rs re-lowered with it. grammar_members_a_member_twice_fails re-recorded: columns 19 and 32 become 14 and 21, where the second `"x"` and `"label"` keys begin.
Fixes: #2625
Pushed: local b65e7672a92f72a362939c757ba2c7f9b6539748
Tests: new grammar_members_twice_points_at_the_key fails on $NIKAIA_OLD (line 4, column 4 with the `also possible` note) and passes; `nikaia test --both-settings --filter grammar_members` 13 ok; a_name_function_build_holds_only_what_it_reaches, grammar_kind_map*, grammar_rule_called_with_an_owned_text both settings ok; lower-std fixpoint holds; clippy -D warnings clean; pre-push green (expectations 976 tests).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Grammars: a `members` field given twice is refused at the second key's line and column, not at the end of the list, and without an unrelated `also possible here` note.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests absent; / 50G free of 252G)
Reviewed: 1a0eca817cc9e18340d0b91d17bae8ab980a11f2ccdda129f45b6a6b064143cc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
