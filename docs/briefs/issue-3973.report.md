Result: done
Pushed: local c3e1f190d537314dfa2bb2b6ba1e3d1265340f98
Gate: green
Tests: new tests/compiler/tests/library_lends_a_text_view.nika --both-settings ok (its shapes, a String parameter, a for element, a field of a view, a let-bound literal, failed with NK1102 on the pre-fix binary); --filter text 347 ok, view 408 ok, clone 42 ok (all --both-settings, tests/compiler); test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: none
Found: none
Needs: none
Changelog: A view of a String handed to a library function whose contract lends the parameter (text::escape_control's `s: borrowed`) is lent as it is, instead of NK1102 asking for a copy that NK1350 then calls needless
Issue: fits I1-I13; the suspected cause was close: NK1102 did read the contract (lends_in), but the rule that lends a text view to a `String` parameter (check_arguments.nika, ADR-text-representation-v2 D11) applied only to this program's own functions (`&& own`)
Friction: none
Body: check_arguments.nika keeps what the contract says (`contract_lends`, from lends_in/lends_in_own) before the print and lookup cases are added, and the D11 rule now lets a text view through to a `String` parameter of a library function when its contract lends it (ADR-views-v5 D2); the lowering already wrote `&str` there. This covers every std free function whose `String` parameter is not in `keeps`; methods keep lends_in's own answer. An if-arm and a closure argument pass too.
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/library_lends_a_text_view.nika tests/compiler/tests/library_lends_a_text_view.stdout
Commit: A view of a String is lent to a library function whose contract borrows it
Fixes: #3973
Reviewed: 6920c983ed1ca790479912548014c8833cc0aa7df7e040e7e725bbcd2bfc8832
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
