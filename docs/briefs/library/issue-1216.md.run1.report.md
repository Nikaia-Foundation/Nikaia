Result: partial
Body: Items 1 and 4 are committed in two commits (issue-1216.step1/step2.report.md). Item 1: `check_core_grammar_call` asks `may_fail_here` as every written call does; a `@stream` entry keeps NK2701 at its walk. Item 4: Part II 10.8 *Left recursion*, the guide's section, the comments of examples/calc and examples/json (the same false sentence). Items 2 and 3 are built and tested in the engine: https://github.com/keywan-ghadami/winnow-grammar/pull/97. Left: after its merge, move the pin (Cargo.toml, crates/unsafe/task-block/Cargo.toml), port `rt::cut` and the `keep:` check to packages/parser-generator, add the tests of items 2 and 3, and take out of guide/grammars.md (*Error recovery*) that an inner commit point ends the parse; the refusal of indirect left recursion with a code; the report of `recover`.
Part: #1216
Pushed: local 9f3a75532f
Tests: a_grammar_entry_called_without_throws_is_refused (NK1343 on $NIKAIA_OLD, passes now, both settings); a_left_recursive_grammar_rule_groups_to_the_left (pins what already worked, passes on the old binary too); tests/compiler filters grammar, ntry, stream, dsl green; examples calc and json; clippy; pre-push green but page-examples, whose EXPECTED.txt was then regenerated and passes. Engine: whole workspace suite, test-edges.sh, clippy, doc tests.
Gate: green
Deviation: The refusal of indirect left recursion is not built, it needs an NK code; today the engine refuses it and the user sees NK1343 around "Indirect left recursion detected (unsupported): a -> b -> a".
Found: no decision yet: the report of `recover(p, sync)` has no way to the program. Part II 10.8 says it yields "p's value or the report", the guide and #1216 give it the type `T?`, and a failed item is `null` with no message. Probe: `grammar P { entry rule block -> Vec[i64?] = "{" xs:recover(stmt, ";")* "}" -> { xs } rule stmt -> i64 = "let" n:dec[i64](digit+) ";" -> { n } }` on `{ let 1; let x; let 3; }` gives 1, null, 3. The engine keeps the errors (`ParseContext::recovered`) only under `Diagnose::Eager`; its default fast pass keeps a count, so a report costs a second pass where something was recovered. To decide: how a program asks for the reports and what type they have.
Needs: none
Changelog: A call of a grammar's entry in a function that neither says `throws` nor handles it is refused with `NK2605`. Direct left recursion in a grammar is specified and groups to the left.
Issue: wrong I7: item 3's repetition does stop on a failed `dec`; in a lowercase rule `digit+` takes the blanks between digits (guide, *Uppercase rules and lowercase rules*), so `1 2` is one run that is no i64, the repetition ends with 0 items, and the real defect is that the reason loses to "expected a digit" one character further; broke I6: item 2 asks for the report to reach the program without saying in which form
Friction: none
Disk freed: 10082 MB (engine clone); nikaia-project-tests 9.2G, free 22G
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
Supervisor: 2026-12-24: accepted; items 1 and 4 done, the NK1414 refusal is #5080, the report of recover is #5074 (owner), items 2 and 3 wait for winnow-grammar pull request 97 (owner merges)
