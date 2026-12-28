Result: done
Files: crates/nikaia-std/src/compiler/check_arm_leaves.nika crates/nikaia-std/src/compiler/lowered/check_arm_leaves.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_tuple_of_views_pushed_into_owned_tuples_is_refused.nika tests/compiler/tests/a_tuple_of_views_pushed_into_owned_tuples_is_refused.stderr
Commit: A tuple of views kept by a push of owned tuples is refused
Body: `a_view_kept_in_a_tuple_part` (check_arm_leaves.nika) looked only at a tuple written out part by part; a name, an element or an alias holding a tuple of views (`let t: (u32, ref String) = (1, name); into.push(t)`, also `insert`, `t[0]` of a `Vec[(u32, ref String)]`, `let u = t`) went unchecked to rustc (NK1343). The new `a_tuple_of_views_kept` checks each part against the type the receiver binds and refuses the push with NK1102 (ADR-282 D2, D19), pointing to `.clone()` (ADR-293 D24). Neighbours checked: `t.clone()` pushed, copied parts, and a view tuple that stays local still run.
Fixes: #2384
Pushed: local 2b0fe71f1d3798f6bcc03af5d81a579edf0bdf6c
Tests: new tests/compiler/tests/a_tuple_of_views_pushed_into_owned_tuples_is_refused (NK1102 .stderr) passes --both-settings; on the unfixed binary (target/bins/d109e10c01be) it FAILED with NK1343 (rustc failed, not a refusal); 10 tuple/view neighbours (a_view_of_an_element_as_a_tuple_part, a_copy_of_a_tuple_of_views_is_owned, a_text_parameter_fills_an_array_of_views, match_tuple_of_views, ...) ok --both-settings; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: An element of a `ref Vec[(u32, String)]` kept by a push gives NK1343, not NK1102 (ADR-282 D2, as for a view struct); `fn hold(pairs: ref Vec[(u32, String)], mut into: Vec[(u32, String)]) { for pair in pairs.iter() { into.push(pair) } } fn main() throws { let mut v: Vec[(u32, String)] = []; let mut n = String(); n.push_str("x"); let ps = [(1, n)]; hold(ps, v); println(v.len()) }` (lines split with `;` here) gives today on HEAD+fix `error[NK1343]` with rustc "mismatched types, expected tuple `(_, nikaia_std::block::Text)`, found reference `&(_, Text)`"; also fails as `for pair in pairs { into.push(pair) }`, `let pair = pairs[0]; into.push(pair)` and `store(pair, into)` with `fn store(keep x: (u32, String), mut into: Vec[(u32, String)])`; cause unknown (suspected: the element's type is not read as a `Ty::Tuple` of views, so neither `a_tuple_of_views_kept` nor NK1102 in check_arguments.nika sees it; settle with scripts/where.nika on the element's Ty)
Found: An element of a `ref Vec[(u32, u32)]` pushed into a `Vec[(u32, u32)]` gives NK1343, not a copy (ADR-387 D1, a tuple of copies copies out); `fn hold(pairs: ref Vec[(u32, u32)], mut into: Vec[(u32, u32)]) { for pair in pairs.iter() { into.push(pair) }; let w = pairs[0]; into.push(w) } fn main() throws { let mut v: Vec[(u32, u32)] = []; let ps = [(1, 2)]; hold(ps, v); println(v.len()) }` gives today on HEAD+fix `error[NK1343]` with rustc "mismatched types, expected tuple `(_, _)`" (Consider dereferencing the borrow); it should print 2; cause unknown (suspected: lowering emits no deref/copy for a tuple element read through `ref`)
Found: A `ref String` parameter pushed in a tuple literal gives NK1343 where `String` runs; `fn hold(name: ref String, mut into: Vec[(u32, String)]) { into.push((1, name)) } fn main() throws { let mut v: Vec[(u32, String)] = []; let mut n = String(); n.push_str("x"); hold(n, v); println(v.len()) }` gives today on HEAD+fix (and on d109e10c0) NK1261 "`ref` is redundant here" then `error[NK1343]` at `hold(n, v)`, rustc "`n` does not live long enough"; with `name: String` it prints 1, and NK1261 says the two spellings mean the same (ADR-282 D2), so it should print 1; cause unknown (suspected: the ledger records a written `ref String` as lent, not kept into `into`)
Needs: none
Changelog: A tuple of views kept by `push` or `insert` into a list of owned tuples is refused with NK1102 and a `.clone()` hint, not an internal compiler error (#2384).
Issue: fine; suspected cause confirmed: the view check of push arguments (`a_view_kept_in_a_tuple_part`) handled only tuple literals
Owner: none
Comment: none
Friction: none
Disk freed: none (15G free, cache 3.5G kept; no new entry over 100 MB)
Reviewed: bdbdccc10aa7a7eafdc5262cd6c04b44e74ab1911dc6f4d3bfd75e431f0628af
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
