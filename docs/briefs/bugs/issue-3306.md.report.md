Result: done
Files: crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_field_of_a_borrowed_element_pushed_into_a_list_of_views.nika tests/compiler/tests/a_field_of_a_borrowed_element_pushed_into_a_list_of_views.stdout
Commit: views: any field of a borrowed element, not text alone, pushed into a list of views is kept as a view, no NK2106 (ADR-views-v4 D5)
Body: check_arguments' `read_field` exempted only text fields from hands_over; it now exempts any field whose type is the unviewed type of the receiver-bound expected view (`unviewed_type(call_expected[at]) == found_here`), marked lent_args so it lowers `out.push(&arm.body)`. Probe `fn kids_into(t: ref Tree, mut out: Vec[ref Tree]) { match t { Tree::Arms(arms) => { for arm in arms { out.push(arm.body) } }, else => {} } }` gave NK2106 "`arm.body` is passed to `push`, which keeps it, but `arm` is only borrowed here", now runs (ADR-views-v4 D5, as `out.push(arm)` and a text field already did). Needs the earlier commit "views: a list of views is bound again after a later local whose field holds what it views", which fixed a rustc NK1343 on a `Vec[ref Tree]` declared before an `Arm` local (`fg` getter shape failed on the old binary too).
Fixes: #3306
Tests: new a_field_of_a_borrowed_element_pushed_into_a_list_of_views (NK2106 on $NIKAIA_OLD f86a3a1d6, ok --both-settings now) and a_list_of_views_is_bound_again_after_a_local_whose_field_it_views (rustc NK1343 on $NIKAIA_OLD, ok now); tests/compiler filters pushed 33/33, view 351/351, list 293/293, rebound 2/2, every test with an NK2106/NK1343/NK1106 .stderr green; lower-std fixpoint (third lower-std, build no-op); clippy -D warnings clean; pre-push green but lowered-digest (set split over two commits, commit.nika wrote it)
Gate: green
Deviation: none
Found: false accept, rustc NK1343 on an owned local's field pushed into an outer list of views: `struct Arm { body: Tree }` `enum Tree { Leaf(i64), Arms(Vec[Arm]) }` `fn make() -> Arm { Arm { body: Tree::Leaf(3) } }` `fn fill(mut out: Vec[ref Tree]) { let local = make(); out.push(local.body) }` `fn main() throws { let mut out: Vec[ref Tree] = []; fill(out); println(out.len()) }` gives NK1343 "Rustc output: `local.body` does not live long enough" on HEAD (and on f86a3a1d6 before this run); the text twin (`struct Arm { name: String }`, `Vec[ref String]`, `out.push(local.name)`) gives the same NK1343; it should be refused by the checker (a view of a local stored into a `mut` parameter outlives it, ADR-views-v4 D5/D16); cause unknown, suspected in the store-escape check of check_arguments.nika (bound_view/lent_args path hands no escape for a local root)
Needs: none
Changelog: Views: any field of a borrowed element (`out.push(arm.body)` on a `Vec[ref Tree]`), not only a text field, is stored into a list of views as a view instead of being refused NK2106 (#3306)
Issue: complete
Friction: scripts/probe.nika refuses a --file in the scratchpad ("not a relative path below the working directory"), though the facts tell probes to live in the scratchpad outside any project; ran target/fast/nikaia run there instead
Disk freed: none (target/nikaia-project-tests 1.2G, / 7.0G free, no new cache entry over 100 MB)
Reviewed: 16a5337427e9acdcc02ddeba96f72a33a4855c926eadb4b8316da68b35fca5f2
Pushed: local 8ace47c5447b104a2ef0bf7d37133b997d33eaf0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
