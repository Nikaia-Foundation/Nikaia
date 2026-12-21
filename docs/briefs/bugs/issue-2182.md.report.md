Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/view_of_a_temporary_let_returned_refused.nika tests/compiler/tests/view_of_a_temporary_let_returned_refused.stderr
Commit: A let bound to a view of a call's result is refused with NK1104 when handed back as String
Body: text_tiers.nika: tier_let marks a let bound to a view of a call's result as unkept (as views_a_temporary does for a direct return, #1287), and tier_block asks unkept_root of a body's last value while its let is still in scope, so `return rest`, the tail `rest` and `let again = rest; return again` all give NK1104 with the .clone() help instead of rustc's NK1343.
Fixes: #2182
Pushed: local 5f86224a73a9c1807a681c5718c02f66a4d82058
Tests: new view_of_a_temporary_let_returned_refused (3 shapes) failed on unfixed $NIKAIA_OLD 1b43b5542 (three NK1343 "cannot return value referencing temporary value"), green --both-settings now; tests/compiler --both-settings filters view 266, text 204, string 33, return 55, trim 4, keep 126, owned_after_view 2 all passed; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: a let bound to a call's owned text, then viewed, is neither kept nor refused: `fn first(s: String) -> String { let t = s.replace(")", ""); return t.trim() }` with `fn main() throws { println(first("(sat) ")) }` (and the form `let r = t.trim(); return r`) gives today NK1343 "Rustc output: cannot return value referencing local variable `t`" (lowered `let t = nikaia_std::block::Text::from(s.replace(')', "")); t.trim()`), on HEAD's build with this fix; it should print `(sat)` as the pushed-buffer form `let mut t = String(); t.push_str(s); return t.trim()` does (kept via __keep.put_viewed), or give NK1104; suspected crates/nikaia-std/src/compiler/buffers.nika decide/plan_of not keeping a let bound to a call's owned text (check: dump the keep plan for both forms), cause not traced
Needs: none
Changelog: Returning a let bound to a view of a call's result is refused with NK1104 — `let rest = s.replace(")", "").trim(); return rest` now gets "You're returning a view of a String" with the `.clone()` help, as the same value returned directly does, instead of a rustc error (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 560M kept, 11G free, no new entry over 100 MB)
Reviewed: f844b99bb20180e0f5927d765c8ac017d263651718ba35a2816cb84b1cf7c316
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
