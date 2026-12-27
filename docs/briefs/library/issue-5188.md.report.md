Result: done
Files: crates/nikaia-compiler/src/ast.nika crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/grammar_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ast.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/lowered/node_numbers.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/node_numbers.nika crates/nikaia-compiler/src/parser_grammar.nika crates/nikaia/src/parser/mod.rs tests/compiler/tests/known/a_rule_that_takes_types_and_is_no_entry_is_refused_as_written.nika tests/compiler/tests/known/a_rule_that_takes_types_and_is_no_entry_is_refused_as_written.stdout tests/compiler/tests/a_rule_that_takes_types_and_is_no_entry_is_refused_as_written.nika tests/compiler/tests/a_rule_that_takes_types_and_is_no_entry_is_refused_as_written.stdout
Commit: A grammar's rule that takes types and is no entry is refused by the name written
Body: The call was rewritten to the rule's copy, `one__i64`, before anything asked whether the rule is an entry. Only a call of an entry is made a copy's now (`GrammarTypesPackage.entries`); a call of another rule stays as written, and the grammar keeps the names of those rules (`GrammarDef.closed`), by which the checker refuses it. So a call of such a rule of a package's grammar (NK1117 "`i64` isn't declared anywhere"), one without brackets (NK1171, NK1245, or "has no entry called `one`") and a `dsl` block naming it say the same. The Rust parser and `complete_again` in `crates/nikaia/src/parser/mod.rs` only fill the two new fields. A `comptime` that calls such a rule is still NK1127, the open point of #5125's run; its note no longer shows `one__i64`.
Fixes: #5188
Tests: known defect a_rule_that_takes_types_and_is_no_entry_is_refused_as_written failed on the unfixed compiler and was moved by `nikaia test --known`; `nikaia test --both-settings` with filters grammar, dsl, no_entry, private_generic and others 191 passed; `it` filters grammar, parser, refusal_lines 110 passed; clippy, fmt, lower-std fixpoint, pre-push green (expectations 1146)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Calling a grammar's rule that takes types and is no entry, `Own::one[i64]("2")`, names the rule as written and proposes `entry rule one`; it showed the name of its copy, `one__i64`. The same holds for a package's grammar, where it was NK1117, for a call without types and for a `dsl` block.
Issue: wrong I7: `emit_core_grammar_entry` only words what it is handed; the copy's name comes from `grammar_types_asked_of` in grammar_types.nika, which made every call of a rule with types a copy's, entry or not
Friction: none
Disk freed: none (nikaia-project-tests 8.3G, 18G free on /; no new entry over 100 MB)
Reviewed: 55ed9650907e002961db1e7065c84d338ce7503430b759364adbce95abc6ac2c
Pushed: local 7b6e1a301ec043cd553032d407cdeee93010d77e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
