Result: done
Pushed: local 6d9c439ac89947a6542eb720ac7009f47f1b1f43
Gate: green
Tests: new a_position_of_an_inline_cut_used_in_its_parent_refused (4x NK1214) and a_position_of_an_inline_cut_used_in_that_cut_builds pass --both-settings; the issue's probe printed `a` on the unfixed binary (466d4d8db) and draws NK1214 now; tests/compiler --filter position 32 ok, --filter cut 56 ok, --filter text_pos 14 ok; nikaia test --std --filter grammar_ 21 ok; lower-std fixpoint clean (std and compiler check without a new error); cargo clippy clean
Deviation: none
Found: none
Changelog: A position taken from a cut written inline (`s.after(p).find(…)`) is now a position of that cut: used in its parent text, or one of the parent used in the cut, is NK1214 instead of cutting the wrong place; a move of one names the cut (ADR-text-positions-v3 D5).
Issue: I7 held in part: `check_pos_text_of` answered null for a `find` on a receiver that is no name (check_pos_text_named), and `check_pos_in_text` reads null as "not followed, runtime check", which only checks a char boundary
Friction: none
Body: CheckPosText gains `inline`; check_pos_text_placed answers a cut written inline (str::before/after/between) as a text of its own, keyed by its written form, for start/end/find/rfind and Regex::find; check_pos_in_text compares the cut's own text through it too (mirror case) and never proves a cut whose text is inline; moves of such a position are refused with a message naming the cut (they were refused before as not known); scalars/bytes treat it as not known, as before; a `let` of one records no pos_view.
Files: crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs tests/compiler/tests/a_position_of_an_inline_cut_used_in_its_parent_refused.nika tests/compiler/tests/a_position_of_an_inline_cut_used_in_its_parent_refused.stderr tests/compiler/tests/a_position_of_an_inline_cut_used_in_that_cut_builds.nika tests/compiler/tests/a_position_of_an_inline_cut_used_in_that_cut_builds.stdout
Commit: A position of a cut written inline is that cut's, NK1214 in its parent
Fixes: #3936
Reviewed: 021688ffd282166e19a2d03ce31be3db870bd5051d27e3fdf30cc7bb78039837
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
