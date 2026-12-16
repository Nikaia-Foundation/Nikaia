Result: done
Files: crates/nikaia-std/src/compiler/check_arm_leaves.nika crates/nikaia-std/src/compiler/lowered/check_arm_leaves.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_text_literal_in_a_tuple_arm_beside_owned_text_is_built.nika tests/compiler/tests/a_text_literal_in_a_tuple_arm_beside_owned_text_is_built.stdout
Commit: checker: a tuple literal arm beside owned text builds its text parts, as a lone `return ("a", 1)` does
Body: Probe `fn f(x: String) -> (String, i64) { return match 1 { 0 => ("a", 1), else => (f"b", 2) } }` gave NK1104 "returning a `(String, ?)` whose parts are views" on HEAD (also the `if`, tail and `let` forms, either arm order); ADR-282 D4 builds a text literal where it is kept, as `return ("a", 1)` alone compiles. Cause traced: the arms `(ref String, ?)` and `(String, ?)` do not meet (`arms_meet_with_holes`, check_arms.nika), so `expect_kept_asked` (check_arm_leaves.nika) asks arm by arm, but built only whole text literals (`text_literal`), never a tuple literal's parts; it now tries `tuple_literal` next, which the lone return gets through `check_core_literal_by_use`. All four forms now compile and run.
Fixes: #1950
Tests: new tests/compiler/tests/a_text_literal_in_a_tuple_arm_beside_owned_text_is_built (match, if, tail, let forms) failed on $NIKAIA_OLD (4 NK1104/NK1103), passes --both-settings on the new build; tests/compiler --filter tuple 65, arm 63, literal 69 passed; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text literal in a tuple arm of an `if` or `match` beside an arm of owned text is built into a `String` where the result wants one, as it is in a lone tuple (#1950).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 557M, 19G free, no new entry over 100 MB)
Reviewed: b5cfb1b3b00e809e7ae943ec5a740681721ab9a64f22d2a250d57eb84527d17d
Pushed: local d356281a706e39fc5277216689a34283b8dbbbcc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
