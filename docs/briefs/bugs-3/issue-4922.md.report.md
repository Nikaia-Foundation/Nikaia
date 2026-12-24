Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/view_changes.nika tests/compiler/tests/a_place_changes_after_the_last_use_of_a_ref_of_it.nika tests/compiler/tests/a_place_changes_after_the_last_use_of_a_ref_of_it.stdout tests/compiler/tests/a_change_while_a_ref_of_a_place_is_used_is_refused.nika tests/compiler/tests/a_change_while_a_ref_of_a_place_is_used_is_refused.stderr tests/compiler/tests/known/a_change_while_a_ref_of_a_place_is_used_is_refused.nika tests/compiler/tests/known/a_change_while_a_ref_of_a_place_is_used_is_refused.stderr 
Commit: A `ref` bound to a place is followed as a view of it
Body: `let v = ref w[1]` was no view to `vc_view_of`, so a change of `w` before the last use of `v` reached rustc (NK1343); it is NK2305 now, as with `let v = w[1]` (ADR-views-v5 D9), also where a lambda captures `v`. A new value (`n = [2, 3]` after `let old = ref n`) is no change and now runs. Met while probing the lambdas of #4922, whose own fix is the commit "A lambda that reads the list its method changes is NK2305", which says `Fixes #4922`.
Part: #4922
Tests: both known defects moved by `nikaia test --known`; on the unfixed compiler the 15 lambda sites and the 3 `ref` sites were NK1343, and a_lambda_beside_the_list_its_method_changes_may_read_what_is_apart was refused wrongly (NK2305 at `bump(w, fn(w) { .. })`). `nikaia test --filter`: lambda 110, retain 2, entry 50, lent 217, change 119, view 463, _ref_ 48, all ok; `it` nk2305 5 ok; pre-push green (expectations 1103); clippy without errors; lower-std at its fixpoint.
Gate: green
Deviation: none
Found: A map read in an argument of a step on its own entry is accepted by the checker and refused by rustc. no decision yet: read `m.len()` before the entry is made, as `w[0].push(w[1].len())` does and prints, or refuse it with NK2305, as `m.entry(3).or_insert_with fn() { m.len() }` is now. Fails the same way: `m.entry(3).or_default().push(m.len())` on a map of lists. Probe (`target/fast/nikaia run p.nika`, built from this commit): `use std::collections\nfn main() throws {\n    let mut m: collections::HashMap[i64, i64] = collections::HashMap()\n    m.insert(1, 2)\n    m.entry(3).or_insert(m.len())\n    println(f"{m.len()}")\n}` gives NK1343, rustc: cannot borrow `m` as immutable because it is also borrowed as mutable. suspected: the lowering binds an argument made in a call ahead only where the receiver is a place (`emit_call_hoisted` and its method twin), and `vc_call_at` in view_changes.nika leaves such an argument out (`entry`); check: lower the probe and read the `or_insert` line.
Found: A list read in the call that changes one of its elements through a mutable view is accepted by the checker and refused by rustc. Expected NK2305 (ADR-views-v5 D11), as `w[0].push_str(w[1])` gives. Probe (`target/fast/nikaia run p.nika`, built from this commit): `fn mk(n: i64) -> String { return f"{n} a" }\nfn main() throws {\n    let mut w: Vec[String] = [mk(1), mk(2)]\n    let mut e = w[0]\n    e.push_str(w[1])\n    println(w[0])\n}` gives NK1343, rustc: cannot borrow `w` as immutable because it is also borrowed as mutable; a lambda fails the same way: `fn main() throws {\n    let mut w: Vec[Vec[i64]] = [[1, 2], [3, 1]]\n    let mut e = w[0]\n    e.retain fn(x) { x != w[1][0] }\n    println(f"{w[0].len()}")\n}`. suspected: `vc_receiver_lent` in view_changes.nika compares an argument with the receiver's own path `e` only, not with what the exclusive view `e` points into; check: trace `call.path` on the probe.
Needs: none
Changelog: A `ref` bound to an element or a field is watched like any view - `let v = ref w[1]`, then `w.push([3])` and a use of `v`, is NK2305 instead of an internal error, and giving the variable a new value while the `ref` is used now works.
Issue: complete
Owner: none
Comment: none
Friction: one `lower-std` that proves view_changes.nika again takes 6 minutes, a cycle about 15; three cycles
Disk freed: none; target/nikaia-project-tests 3.0G, 26G free; new entry over 100 MB: rust-library-user/8fc7faf0 929 MB
Reviewed: 6526fb849657e6ce91e5cedc3d0a3d459ed941934c7931dc3ca8c4c232265831
Pushed: local 59e283972b930cd5b1258c5b1ab8b753bfbc2d69
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
