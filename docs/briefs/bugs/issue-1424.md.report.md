Result: done
Files: crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/project_check.nika crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/project_check.rs crates/nikaia-std/src/compiler/lowered/ty.rs tests/compiler/tests/walk_arms_with_a_deadline_name_both_types.nika tests/compiler/tests/walk_arms_with_a_deadline_name_both_types.stderr tests/compiler/tests/walks_a_list_lends_are_not_used_up.nika tests/compiler/tests/walks_a_list_lends_are_not_used_up.stderr tests/compiler/tests/walks_in_a_list_are_walked_after_drain.nika tests/compiler/tests/walks_in_a_list_are_walked_after_drain.stderr tests/compiler/tests/walks_in_a_list_are_walked_after_drain.stdout tests/compiler/tests/par_iter_to_a_function.stderr
Commit: A sequence a list lends is refused when used up, and a walk with a deadline says so in a message
Body: NK2702 now refuses a sequence a list lends that would be used up: a `for` binding over a list of walks (`for v in ws { v.count() }`) and an index (`ws[0].count()`), naming ADR-105 D2 and ADR-094 D4 and pointing at `drain()`, which works (new test). The summary counts them as "N sequences used up out of a list". `spoken` (ty.nika) adds "with a deadline (`within:`)" to a Seq whose shape is timed, so NK1245 names both arms instead of "are  and X". par_iter_to_a_function.stderr was updated for the new wording in NK1102.
Fixes: #1424
Tests: the 3 new tests in tests/compiler pass; the 2 refusal tests failed on the unfixed binary (the drain test is the positive form and passed there); the 33 touched tests (NK2702, NK1245, walked-twice, within:) pass; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: item 1 is refused, not built (the issue allowed either; ADR-105 D2 gives the walk the element by value and a list only lends it)
Found: `let mut ws = [xs.iter().map(fn(x) { x * 2 })]` with `let v = ws.first() ?? return; println(f"{v.count()}")` (likewise `ws.get(0)`, and `for (i, v) in ws.iter().enumerate() { v.count() }`) passes the checker and rustc refuses it with NK1343 "cannot move out of `*v`"; it should be NK2702 as for `for v in ws` (ADR-094 D4 lends the element). Traced: `view_of_type` (check_types.nika:45) turns a Seq into Unknown, so a view of a sequence is never marked lent. Whether to refuse a list of sequences outright or to mark a `ref Seq` view: no decision yet
Found: `let xs = [1, 2, 3]; let ws = [xs.par_iter().map(fn(x) { x * 2 }), xs.par_iter().map(fn(x) { x + 1 })]; for v in ws.drain() { println(f"{v.count()}") }` passes the checker and rustc refuses it with NK1343 "expected closure, found a different closure"; one element works. It should either be refused by the checker or run (a list of walks of one item type is well typed by Part II). Suspected: the emitter's list literal of walks (no boxing of the closure types); refuse or box: no decision yet
Needs: none
Changelog: Walks in a list: using up a sequence a list lends (`for v in ws`, `ws[0]`) is NK2702 with the way out `drain()`, no longer a rustc NK1343; a walk with a `within:` deadline says so in NK1245 and NK1102.
Issue: broke I7: the cause was unmarked and the fix left open ("either refuse or emit") with no decision
Owner: none
Comment: none
Friction: none
Disk freed: none needed; cache 485M, disk 20G free of 252G, no new entry over 100 MB
Reviewed: 7f1e93731a02393f4c0151230361a65822b1341153699b42ccc6b0dd3390a2e8
Pushed: local 9ca968103455a8d640b9c29b41833e09d65f0930
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
