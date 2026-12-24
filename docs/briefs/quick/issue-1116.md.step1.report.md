Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs tests/compiler/tests/text_in_a_tuple_a_collection_takes_is_no_path.nika tests/compiler/tests/text_in_a_tuple_a_collection_takes_is_no_path.stderr
Commit: A collection refuses text inside a tuple or a list where its element holds an fs::Path, and a path where it holds text (NK1102)
Body: `pairs.push(("a", 1))` on a `Vec[(fs::Path, i64)]` was accepted by the checker and refused by rustc (NK1343); it is NK1102 now, as a `let`, a parameter, a field and a `return` refuse it already (NK1102-NK1106). `texts.push(p)` of a path into a `Vec[String]` likewise (ADR-319 D5).
Part: #1116
Tests: text_in_a_tuple_a_collection_takes_is_no_path fails before the fix (NK1343) and passes after it
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A collection of tuples or lists with an `fs::Path` inside refuses text there with `NK1102`, and a collection of text refuses a path, instead of an internal compiler error.
Issue: complete
Reviewed: 952f67e045d9992b782d58e26d231cf72c69ab409b019a2adcf411ee400da282
Pushed: local 301fc6209f68199629c58430a27042d388d5b0e8
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
