Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/30-nikaia-tooling.md tests/compiler/tests/own_part_kept_in_outer_views.nika tests/compiler/tests/own_part_kept_in_outer_views.stderr tests/compiler/tests/own_part_kept_in_outer_views_valid.nika tests/compiler/tests/own_part_kept_in_outer_views_valid.stdout
Commit: Refuse a part of an owned local kept as a view in an outer list (NK1102)
Body: check_core_call_on_own_kept_as_a_view took every field or index read as a view whatever its root, so `out.push(local.body)` into `mut out: Vec[ref Tree]` reached rustc (NK1343); the new check_core_call_on_part_outlived refuses a field/index part whose root is a plain `let` the body owns, bound after the receiver's root and neither lent nor a view, with NK1102 naming `.clone()` (ADR-views-v5 D5); a value bound before the list stays valid. Spec NK1102 row gains the sentence.
Fixes: #3462
Tests: own_part_kept_in_outer_views (Tree field, text field, `arms[0].name`, main's later local: 4x NK1102) and _valid green --both-settings; on the unfixed binary a2656f030 the first FAILED (rustc failed, not a refusal); pre-push green incl. expectations (890); clippy clean
Gate: green
Deviation: none
Found: false accept, rustc NK1343 "mismatched types" for a whole owned struct local pushed into a list of views: `struct Arm { name: String }` / `fn make() -> Arm { let mut s = String(); s.push_str("x"); Arm { name: s } }` / `fn fill(mut out: Vec[ref Arm]) { let local = make(); out.push(local) }` / `fn main() throws { let mut out: Vec[ref Arm] = []; fill(out); println(out.len()) }` gives NK1343 at fill's push; should be a checker refusal naming `.clone()` (ADR-views-v5 D5) as the text twin `out.push(local)` into Vec[ref String] already gets NK1102; suspected: check_core_call_on_own_kept_as_a_view (check_core_call_on.nika) handles only text/bytes owned values, check: same probe with String gives NK1102
Found: false refusal by rustc of a valid program, NK1343 "`a.name` does not live long enough" for a lent parameter's field stored into a `mut` parameter list of views: `struct Arm { name: String }` / `fn fill(mut out: Vec[ref String], a: Arm) { out.push(a.name) }` / `fn main() throws { let mut out: Vec[ref String] = []; let mut s = String(); s.push_str("x"); let a = Arm { name: s }; fill(out, a); println(out.len()) }` gives NK1343; ADR-views-v5 D32 says a view of a lent parameter stored into a `mut` parameter is valid, so it should compile and print 1; cause unknown (suspected: the lowered signature gives `out`'s items and `a` unrelated lifetimes)
Needs: none
Changelog: Fixed: a part of a value the body owns (`local.body`, `items[0].name`) pushed into an outer list of views is refused with NK1102 naming `.clone()`, not by rustc
Issue: wrong I7: the suspected check_arguments.nika store-escape path is not the site, the cause is check_core_call_on_a_view_given in check_core_call_on.nika taking every field/index read as a view; the issue cites ADR-views-v4, which no longer exists (v5 is current)
Friction: `nikaia fmt` of check_core_call_on.nika rewrites 519 lines of HEAD's own file (HEAD is not in fmt style), so my hunks had to be laid out by hand from a scratch fmt copy
Reviewed: f9faf02cc098164be2907cae26905532426ea3695fc002ba60bff5aa7abbb969
Pushed: local 3555ee055ae5cf18eb3c89e96c927cb42a701070
Disk freed: none; target/nikaia-project-tests absent after the run, / 5.5G free of 252G (86% used), no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
