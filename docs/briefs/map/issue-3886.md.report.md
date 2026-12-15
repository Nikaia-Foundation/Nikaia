Result: done
Files: crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/known/a_kept_byte_view_stored_in_a_map_is_handed_over_as_it_is.nika tests/compiler/tests/known/a_kept_byte_view_stored_in_a_map_is_handed_over_as_it_is.stdout tests/compiler/tests/a_kept_byte_view_stored_in_a_map_is_handed_over_as_it_is.nika tests/compiler/tests/a_kept_byte_view_stored_in_a_map_is_handed_over_as_it_is.stdout
Commit: A kept ref Bytes the body stores as a view is a run of bytes, so the caller lends it and copies nothing into a temporary
Fixes: #3886
Changelog: A `keep` parameter of type `ref Bytes` that the body stores as a view (a `ref Bytes` map key or list element) now lowers: it takes the caller's bytes as they are instead of a copy that died with the call (NK1343 "temporary value dropped while borrowed").
Reviewed: 9b1356f6eb7da6d2b931ca078da84a90c941ad467bdce517466887cb4659389d
Pushed: local 86d22f7ff3354be0825cedab410f8b37432ae76e
Body: Not the par_fold: a plain `c.add(b)` failed the same way. `keeps_its_bytes` (keeps.nika) widened a kept `ref Bytes` to `&'a Bytes` even where the body stores the view itself in a place of views (`HashMap[ref Bytes, i64]`, `&'a [u8]`), so every caller wrapped `&*nikaia_std::bytes::kept(arg)`, a Cow made for the call and dropped with it, while the callee needed it for `'a`. Now a parameter the contract's `stores` (ADR-tether-v1 D27) names as stored stays `&'a [u8]` and is lent as it is; ADR-373 D4's owner stays for keeps through a clone or a cut. First commit pins the issue's probe as a known defect; the second is the fix, and `nikaia test --known` moved the test into tests/.
Tests: fails-before: known test red on b02fefbd (NK1343 temporary value dropped while borrowed), green after; probe matrix (plain local, struct field, for over rows, for_each lambda, the issue's par_fold) all print; nikaia test --filter bytes --both-settings 67 ok, --filter keep 252 ok, --filter par_fold 4 ok; cargo test it bytes_owner:: 7 ok; clippy clean; pre-push green incl. expectations (890); fixpoint: second lower-std changed nothing more.
Gate: green
Deviation: none
Found: a view field of a struct parameter pushed into a `mut` parameter's place lowers without tying the two lifetimes, rustc refuses it (cause suspected: views.nika places_stored_in takes a lent value holding views as no source, the #2417 branch asks `!rsrc_lent`; settle by checking that `fill`'s contract stores lack `c:r`). Probe, a package with only [package], built from HEAD 86d22f7f: `struct Row { name: ref String }  struct Names { seen: Vec[ref String] }  impl Names { fn add(mut self, keep name: ref String) { self.seen.push(name) } }  fn fill(mut c: Names, r: Row) { c.seen.push(r.name) }  fn main() throws { let mut s = String()  s.push_str("a")  let r = Row { name: s }  let mut c = Names { seen: [] }  fill(c, r)  println(f"{c.seen.len()}") }` gives NK1343 `Rustc output: lifetime may not live long enough` (lowered `fn fill(c: &mut Names<'_>, r: &Row<'_>)`); it should print `1`, since the checker accepted it and NK1343's help calls it a bug in Nikaia. Also failing: `keep r: Row`, `c.add(r.name)` in place of the push, and the same with `ref Bytes` fields.
Needs: none
Issue: wrong I7: the suspected emit_fold step closure is not the cause, a plain call `c.add(b)` outside any grammar failed alike; the cause was keeps_its_bytes widening a view-stored keep to `&'a Bytes`
Friction: none
Disk freed: 629M (my scratch target); target/nikaia-project-tests 1.7G, / 34G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
