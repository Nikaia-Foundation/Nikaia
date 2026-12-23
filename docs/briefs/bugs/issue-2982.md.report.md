Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_collect_through_cloned_of_literals_builds.nika tests/compiler/tests/a_collect_through_cloned_of_literals_builds.stdout
Commit: Text tiers: cloned() of a walk of a static-text list keeps the list's text owned
Body: method_kinds in text_tiers.nika: `cloned()` of a walk (iter/filter/rev/skip/take/step_by) of a declared list is owned text (ADR-collections-v4 D11), so the walked list is demoted to text of its own via demote_inside, as clone()/to_vec() of it already were; before, the list stayed &'static str while the collect target was String, and rustc refused the collect (NK1343). nikaia fmt also re-indented three mis-indented lines in decide_tiers.
Fixes: #2982
Tests: new tests/compiler/tests/a_collect_through_cloned_of_literals_builds (HashMap[String,String], HashMap[String,i64], Vec, HashSet, filter+cloned, function return) passes --both-settings; on the unfixed $NIKAIA_OLD it FAILED with NK1343; --filter collect 18 passed (both settings), --filter clone 40 passed; pre-push green
Gate: green
Deviation: none
Found: a mixed map (static and owned text keys) collected straight from a list walk without cloned() lowers to `ps.iter().either_pairs().collect()` and rustc refuses it: `fn own(s: String) -> String { let mut g = String(); g.push_str(s); return g }` with `fn main() throws { let ps: Vec[(String, String)] = [("a","1"),("b","2")]; let mut m: collections::HashMap[String, String] = ps.iter().collect(); m.insert(own("c"), own("3")); println(f"{m.len()}") }` (and `use std::collections`) gives today NK1343 "the method `either_pairs` exists for struct `std::slice::Iter<'_, (&str, &str)>`, but its trait bounds were not satisfied", should print 3 (same program without the insert builds via the #2601 tuple_collects `.cloned()`); suspected: check_core_method.nika, the #2601 tuple_collects block marks only a plain collect's receiver, not an either_pairs/either_keys/either_values step over a lent tuple walk (settle: mark it and see the lowered text gain `.cloned()` before `.either_pairs()`)
Needs: none
Changelog: Collecting `list.iter().cloned()` of a list of string literals into a `HashMap[String, String]` (or a `Vec[String]`, `HashSet`) builds; it drew an internal error (NK1343).
Issue: wrong I7: the suspected cause (the list and the map sit on different text tiers) holds, but the fix is not to share the static tier: cloned() hands on owned text by ADR-collections-v4 D11 (a static target then draws NK1103), so the list is demoted to owned text instead
Owner: none
Friction: none
Disk freed: none; target/nikaia-project-tests 2.4G, / 8.0G free, no new cache entry over 100 MB
Reviewed: b76da4847cfd009ae6c3875f32b4430111448d2be7ec5feca04613d3cdc744d2
Pushed: local 00359f29494edd100d28ffe700b933457c1eee1a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
