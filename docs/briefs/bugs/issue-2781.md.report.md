Result: done
Files: tests/compiler/tests/a_returned_map_read_leaves_a_later_list_match_by_reference.nika tests/compiler/tests/a_returned_map_read_leaves_a_later_list_match_by_reference.stdout
Commit: pin #2781: a map read handed back by a return leaves a later list match binding by reference
Body: The Found's probe (the Variable arm of check_pos_text_of rewritten to `return state.facts.pos_texts.get(local.id)?.clone()` in a git archive copy of 9e63f6de3, `NIKAIA_LOWER_CACHE_SALT=x2781a $NIKAIA_OLD lower-std --sysroot COPY/crates`) already keeps `Ty::Named { name: ref item, args: ref inner, .. }` in lowered/check_core_places.rs on develop. Fixed by "A match on a list's element after a map read binds its parts by reference: only a map read in the subject makes it a map's read" (Fixes #2938, 2026-11-29): `state.flow.read_a_map`, set by the `get` in a `return` (only a `let` resets it), leaked into a later `match args[0]`, whose arms then bound by value (E0308). Checked: a binary built from HEAD with that commit's three lines in check_core_flow_match taken out drops `ref` again on the same probe (salt x2781b) and refuses the new test with NK1343 at both matches; tree restored and rebuilt. Not the suspected lent_bindings / std_gets id collision.
Fixes: #2781
Tests: new tests/compiler a_returned_map_read_leaves_a_later_list_match_by_reference ok (both settings); it failed with NK1343 (lines 36 and 54) on the binary without the fix for #2938; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the cause was not the lent_bindings / std_gets id collision it suspected but `state.flow.read_a_map` leaking from a `return`'s map read into a later match subject, already fixed under #2938
Owner: none
Comment: none
Friction: none
Disk freed: scratch git archive copy deleted; target/nikaia-project-tests absent, 16G free of 252G
Reviewed: 7c31dfe131a49b155790192a0a11ee6d55a9f52e6de7b642873357e7c846bb02
Pushed: local 1cc676ef99c3907355f92c5387ee1ba39a5680e0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
