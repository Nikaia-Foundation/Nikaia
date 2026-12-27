Result: done
Files: crates/nikaia-compiler/src/check_arith.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs tests/compiler/tests/an_open_number_got_past_a_block_that_leaves_or_another_get.nika tests/compiler/tests/an_open_number_got_past_a_block_that_leaves_or_another_get.stdout
Commit: A ?? over an open number takes a block that leaves, or another open number, as its fallback
Body: Two commits. Step 1 ("A get past a jump over a list of untyped literals ..."): the emitter no longer writes `num::value` around a `get` already lowered with `.copied()` (emit_core_flow.nika), whose result type rustc cannot resolve for a number still open; a `Vec::get` over a `Vec()` filled by `push(1)` is copied too (`open_items_of`, check_core_method.nika). Step 2, a defect in the same area: `xs.get(k) ?? { return false }` and `xs.get(k) ?? ys.get(k) ?? return false` over `[1, 2]` were refused with NK1342 (NK1245 for the block over a `Vec()` filled by `push`); both rules now ask `leaves` and not only `jumps`, and NK1342 lets an open integer fall back to an open integer.
Fixes: #947
Tests: New get_or_return_compared_over_literals (13 forms, numbers and text): NK1343 on $NIKAIA_OLD, green now with --both-settings. New an_open_number_got_past_a_block_that_leaves_or_another_get: NK1342 on $NIKAIA_OLD, green now with --both-settings. Green: `--filter` jump (28) and past_a (30) after step 1, coalesce (50) and fallback (63) after step 2; clippy; lower-std fixpoint; pre-push at each step (expectations 990 tests).
Gate: green
Deviation: none
Found: A map nothing types, filled by `insert("a", 1)` and read past a jump, ends in NK1343. Whole program: `use std::collections⏎fn f(k: i64) -> bool {⏎    let mut m = collections::HashMap()⏎    m.insert("a", 1)⏎    let key = if k == 0 { "a" } else { "b" }⏎    let x = m.get(key) ?? return false⏎    return x == 1⏎}⏎fn main() throws { print(f"{f(0)} {f(5)}") }` (⏎ is a line break), run with `nikaia run F.nika`, gives NK1343 "can't compare `&{integer}` with `{integer}`"; expected `true false`, which the same program prints with `let mut m: collections::HashMap[String, i64] = collections::HashMap()`. The same NK1343 with the last two lines of `f` replaced by `return (m.get(key) ?? return false) == 1` or by `return (m[key] ?? return false) == 1`; `let x = m[key] ?? return false` works. Suspected: the map's value type is Unknown at the read, so `check_core_ops_coalesce` (check_core_ops.nika) and `check_core_stmt.nika` put no `copied_jump_reads` or `copied_walks` fact on it; check that settles it: print `inner` in `check_core_ops_coalesce` for the probe.
Needs: none
Changelog: Fixed: `let x = xs.get(k) ?? return false` over a list of number literals nothing types (`[1, 2]`, `[1.5, 2.5]`, a `Vec()` filled by `push(1)`) binds the number; it ended in an internal compiler error (NK1343). Over such a list, `?? { return false }` and `xs.get(k) ?? ys.get(k) ?? return false` are no longer refused with NK1342.
Issue: wrong I7: the comment's cause (`&{integer}` against `{integer}`, a missing copy) no longer holds for a list literal; the element was copied twice, `.copied()` and then `num::value`
Owner: none
Friction: none
Disk freed: none; target/nikaia-project-tests 3.5 GB, / 30 GB free, no new cache entry over 100 MB
Reviewed: fa5facdd9465346537e0c26de8b56d86847082bec9f582a0292f3101b8be1cab
Pushed: local 86dcdd730097ac5542cda8d1271ebaca7ef88f32
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
