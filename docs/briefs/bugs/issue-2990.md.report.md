Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/own_text_kept_where_a_view_is_declared.nika tests/compiler/tests/own_text_kept_where_a_view_is_declared.stderr
Commit: Refuse own text kept by a std method where the items are declared views (NK1102), not NK1343
Body: std method arguments were checked against the unbound signature, so a kept `T` bound to a text view (`Vec[ref String]`, a tuple holding one) took an owned local's `String` and rustc refused the lowered push (NK1343); check_core_call_on_own_kept_as_a_view now refuses it with NK1102, as the `let` declared so is refused (NK1103); a view, a literal, a lent parameter, a field or an element still fit.
Fixes: #2990
Tests: new own_text_kept_where_a_view_is_declared green on --both-settings, FAILED on the unfixed binary (target/bins/a2abd9b715cd, NK1343 rustc failed); probe matrix push/insert/tuple/view/literal as expected; lower-std fixpoint holds; pre-push green
Gate: green
Deviation: none
Found: false refusal NK1102 on an owned parameter pushed into a local list of views: `fn f(s: String) -> i64 { let mut v: Vec[ref String] = []; v.push(s); return v.len() as i64 }` with `fn main() throws { let mut n = String(); n.push_str("x"); println(f(n)) }` gives NK1102 today (NK1343 before this fix), should print 1 (a `String` parameter is a view, ADR-text-representation-v2 D2, ADR-views-v4 D2); suspected: keep inference (keeps.nika) counts the push into a local list as keeping, so `s` lowers owned and a_lent_parameter in check_core_call_on_a_view_given is false; settled by tracing the keep set of `f`
Needs: none
Changelog: Fixed: text built in a function and pushed into a list whose items are declared `ref String` (or a tuple holding one) is refused with NK1102, like the `let` (NK1103), instead of an internal compiler error (NK1343).
Issue: wrong I7: the cause was not the lowering's argument emission but the checker, which checks std method arguments against the unbound signature and so never compared the kept `T` (a view) with the owned `String` given; the issue also cites ADR-282, archived into ADR-text-representation-v2
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 2.4G, 6.6G free on /, no new entry over 100 MB)
Reviewed: c45aa1733bea81af599cb04b06a7ab5b14fa7d724c414534a8fb234e21d855e1
Pushed: local e4b07badde71abb6bc49587ed82d100b2988cbca
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
