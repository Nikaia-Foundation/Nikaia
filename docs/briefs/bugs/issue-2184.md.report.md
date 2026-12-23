Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/check_texts.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered/check_texts.rs tests/compiler/tests/a_view_pushed_from_a_nested_literal_list_is_refused.nika tests/compiler/tests/a_view_pushed_from_a_nested_literal_list_is_refused.stderr tests/compiler/tests/a_nested_list_of_text_literals_is_built_where_kept.nika tests/compiler/tests/a_nested_list_of_text_literals_is_built_where_kept.stdout
Commit: text tiers: a for walking an element of a nested literal list knows its source, so a pushed view draws NK1102
Body: text_tiers.nika element_word and the For binding followed only a declared flat list; a `for w in runs[0]` (or a local bound to it) got no `from`, so D29 still_into never demoted the literal and rustc gave NK1343; a TierLocal `inner` (Declaring + path) now carries the list a local or a for binding reads, element_word returns path+[0]. Also check_texts_text_for (ADR-282 D4) now builds a nested `[["b"], ["c"]]` kept as `Vec[Vec[String]]`, which drew a false NK1103 before (the flat form was accepted).
Fixes: #2184
Tests: new a_view_pushed_from_a_nested_literal_list_is_refused (unfixed: check passed, rustc NK1343) and a_nested_list_of_text_literals_is_built_where_kept (unfixed: NK1103), both green --both-settings; it filters literal/pushed/still/nested/for_walks/list_of 121 passed; lower-std fixpoint; cargo fmt; pre-push green
Gate: green
Deviation: a nested twin of a flat program that pushes the walked literal into a list also given owned text (`let runs: Vec[Vec[String]] = [["b"]]; for w in runs[0] { argv.push(w) }; argv.push("x".to_string())`) ran as Mixed before and is now refused NK1102, as its flat twin is (ADR-282 D29)
Found: none
Needs: none
Changelog: Fixed: a view pushed from a nested list of text literals is refused with NK1102 at the push instead of failing in rustc, and a nested list of text literals kept as `Vec[Vec[String]]` is built owned instead of refused NK1103.
Issue: wrong I7: the cause is text_tiers.nika element_word and the For binding (no `from` for an element of a nested list), not check_takes.nika
Owner: none
Comment: none
Friction: started one stray polling loop by mistake and killed it; no other friction
Disk freed: none (cache 560M, / 14G free, no new entry over 100 MB)
Reviewed: e8dcd6da53291a4dab6d0f3c6ff4355d15c2156042f3cb3249a2dc458f8e0df2
Pushed: local 69ecbb1f0ad3f684aaf5a8b1df9384767e5bc3df
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
