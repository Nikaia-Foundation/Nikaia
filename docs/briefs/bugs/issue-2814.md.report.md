Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_part_of_an_indexed_element_is_stored_as_a_view.nika tests/compiler/tests/a_part_of_an_indexed_element_is_stored_as_a_view.stdout
Commit: views: a field of an element read in place, ns[0].raw, goes into a struct field or a list as a view (ADR-views-v4 D5)
Body: Cause traced: text_tiers.nika walked_part knew only a for binding (TierLocal::walked) and its fields, so tier_struct_field and put_into_container kept E.v owned and the emitter moved ns[0].raw out of the list (rustc "cannot move out of a shared reference", NK1343), while the checker accepts it as a view (ADR-views-v4 D5); walked_part now counts an element read in place out of a place (`ns[0]`, `ns[i]`, `w.ns[0]`, not a range) where nothing walked leaves the body (local_walks), as #2478 did for `for n in ns`. Probe `fn main() throws { let ns = [N { raw: make() }]  let mut es: Vec[E] = []  es.push(E { v: ns[0].raw })  println(es[0].v) }` gave NK1343, now prints `abc def`; also fixed: `es.push(ns[0].raw)` into Vec[String], `let e = E { v: ns[0].raw }`, `ns[i].raw`, `w.ns[0].raw`, and `es.push(E { v: ss[0] })`. The Found's second shape (`for s in ss { es.push(s) }`) already printed `abc def` on develop before this run (fixed by "views: a part of a for binding goes into a struct field or a list as a view", #2478). `es.push(ss[0])` into Vec[String] stays NK1131 (a checker refusal, not an ICE). Only lowered/text_tiers.rs changed; the new binary's lower-std is a fixpoint.
Fixes: #2814
Tests: new tests/compiler/tests/a_part_of_an_indexed_element_is_stored_as_a_view (--both-settings green; on $NIKAIA_OLD it FAILED with NK1343 rustc); tests/compiler --filter a_part_of_a (10 ok, both settings); it text_tiers:: 58 ok; tests/compiler --filter view 311 ok
Gate: green
Deviation: none
Found: a text field of a local list's element stored as a view into another local list, then the list changed while the store is still read, is a rustc ICE instead of NK2305: `struct N { raw: String }  struct E { v: String }  fn make() -> String { let mut s = String()  s.push_str("abc def")  return s }  fn main() throws { let mut ns = [N { raw: make() }]  let mut es: Vec[E] = []  for n in ns { es.push(E { v: n.raw }) }  ns[0].raw = make()  println(es[0].v) }` gives `error[NK1343]: Internal compiler error` with `Rustc output: cannot borrow ns as mutable because it is also borrowed as immutable` (same with `es.push(E { v: ns[0].raw })` and with `ns.push(N { raw: make() })` in place of the write; it should be refused NK2305 like a changed source of a `let` view, ADR-views-v4); suspected: view_changes.nika vc_view_of / the VcView set sees only `let` views, not a list that a push makes hold views of another list (check: whether vc_analyse records any view of ns for the push)
Needs: none
Changelog: Views: a field of a list element read in place (`es.push(E { v: ns[0].raw })`, `let e = E { v: ns[0].raw }`, `es.push(ns[0].raw)`) is stored as a view, no longer an internal compiler error (NK1343) (#2814)
Issue: broke I5: the Found's probe says "same N, E, make as above" and does not hold their definitions, so the run guessed them
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, disk 8.0G free; new cache entry over 100 MB: rlib/df8bcfe6 388 MB)
Reviewed: 84faed979297e56905037db5d79d44f382ae66c1ea421630c41c2a100fe2924c
Pushed: local 5e55b8637320cfd93f5c056640fd90894f5ca8bf
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
