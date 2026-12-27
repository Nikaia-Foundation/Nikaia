Result: done
Tests: the probe prints 0 and 2045 (before 9 and 2045); `nikaia test --both-settings` over 1317 `tests/compiler` programs: 1308 passed, 9 failed, of which seven `*_keeps_its_box` counted fewer allocations and were re-recorded (then 10 of 10 ok), `drive_check_turn` passed when run alone, and `registry_check_accepts_a_matching_entry` fails for want of `ssh-keygen` on this machine; `it` tests (specification, ledgers, accepted, examples, box) 60 passed; clippy clean; `unproved --check` current; callgrind before/after: probe 408,819/408,048, rbtree 200000 741,698,247/662,854,470, cfold 16 68,757,426/55,137,897, deriv 7 35,306,376 both
Gate: green (on the finishing commit; the pre-push run for the first commit, "A boxed part whose name is a Rust keyword keeps its box", was red on `lowered-digest` and on `expectations` through `lowered_digest_names_its_set` alone, because its lowered files were partly staged; `commit.nika` then wrote the digest of the committed set, and pre-push was not run again on that commit by itself)
Deviation: the case "a caller whose tree lives shorter than the result (new boxes)" makes no new boxes, because a tree handed over by value is already built outside the task's block, so the test reads the results after the turns instead; a boxed part named with a Rust keyword (NK1343) was fixed first as its own commit, since the change would have made it more common; seven existing expectations now record lower allocation counts
Found: `let r = (c.signature ?? return -1).result ?? return -2` with `struct Con { signature: Sig? }`, `struct Sig { result: Vec[String]? }` and a lent `c: Con` passes the checker and stops with `error[NK1343]: Internal compiler error.` / `Rustc output: cannot move out of a shared reference.`; two separate `let`s are the form used elsewhere
Needs: none
Changelog: A function that rebuilds a node of its tree and puts one child back as it is, such as an insert into a search tree, works in the old node's memory; inserting 200,000 keys into the red-black tree of `benches/memory` takes 11 % fewer instructions.
Issue: wrong I<n> not determined (I did not read docs/issues.md): the case of a caller whose tree lives shorter than the result cannot arise for a tree taken by value
Owner: none
Comment: none
Friction: about 40 minutes waiting for the driver's uncommitted merge in the shared checkout, and one build lost when `target/fast/incremental` disappeared while it ran
Pushed: local 596cc8a288a91066a44c83b18cbf494a5a3bf692
Commit: A function that puts a part of its tree back works in the boxes of the tree
Files: crates/nikaia-compiler/src/emit_core_below.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_below.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_misc.rs tests/compiler/tests/a_boxed_part_under_a_rust_keyword_keeps_its_box.nika tests/compiler/tests/a_boxed_part_under_a_rust_keyword_keeps_its_box.stdout crates/nikaia-compiler/src/check_boxes.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_tail_holes.nika crates/nikaia-compiler/src/lowered/check_boxes.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_tail_holes.rs crates/nikaia-compiler/src/lowered/rebuild_trees.rs crates/nikaia-compiler/src/lowered/rebuilds.rs crates/nikaia-compiler/src/lowered/reuse_report.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/rebuild_trees.nika crates/nikaia-compiler/src/rebuilds.nika crates/nikaia-compiler/src/reuse_report.nika docs/specification/10-nikaia-light.md docs/specification/30-nikaia-tooling.md docs/specification/adr/adr-views-v5.md tests/compiler/tests/a_child_lent_in_a_turn_keeps_its_box.nika tests/compiler/tests/a_child_lent_in_a_turn_keeps_its_box.stdout tests/compiler/tests/a_child_lent_on_one_branch_keeps_its_box.stdout tests/compiler/tests/a_child_lent_then_handed_on_keeps_its_box.nika tests/compiler/tests/a_child_lent_then_handed_on_keeps_its_box.stdout tests/compiler/tests/a_child_moved_on_either_branch_keeps_its_box.nika tests/compiler/tests/a_child_moved_on_either_branch_keeps_its_box.stdout tests/compiler/tests/a_child_passed_through_in_a_turn_keeps_its_box.nika tests/compiler/tests/a_child_passed_through_in_a_turn_keeps_its_box.stdout tests/compiler/tests/a_child_passed_through_keeps_its_box.nika tests/compiler/tests/a_child_passed_through_keeps_its_box.stdout tests/compiler/tests/a_nested_child_moved_into_a_rotation_keeps_its_box.nika tests/compiler/tests/a_nested_child_moved_into_a_rotation_keeps_its_box.stdout tests/compiler/tests/a_tree_function_that_keeps_a_child_reuses_its_boxes.nika tests/compiler/tests/a_tree_function_that_keeps_a_child_reuses_its_boxes.stdout tests/compiler/tests/check_reuse.nika tests/compiler/tests/check_reuse.stdout tests/compiler/tests/moved_tree_reuse.nika tests/compiler/tests/moved_tree_reuse.stdout tests/compiler/tests/moved_tree_with_an_end.nika tests/compiler/tests/moved_tree_with_an_end.stdout
Fixes: #4983

> A function that takes its tree by value now works in the old boxes. #4983 is finished, in two local commits; nothing is pushed.
> 
> **What works now**
> - The issue's probe prints `0` and `2045` (before: `9` and `2045`).
> - `nikaia test --known` moved `a_tree_function_that_keeps_a_child_reuses_its_boxes` into `tests/`.
> - The function gets the same plan as an owned version. It also covers a child ignored with `_`, and one the pattern looks into.
> - `--reuse` reports it at the node and at the call.
> - The new test `moved_tree_reuse` covers a child kept in one arm and rebuilt in another, trees built in a loop turn, and a node whose parts go to another function.
> - `moved_tree_with_an_end` covers a tree holding parts with a `Drop`: it still gets new boxes.
> - D36, Part I and Part III say so too.
> 
> **Measurements (callgrind instructions, before and after)**
> 
> | Program | Before | After |
> |---|---|---|
> | the probe | 408,819 | 408,048 |
> | `rbtree` 200000 | 741,698,247 | 662,854,470 |
> | `cfold` 16 | 68,757,426 | 55,137,897 |
> | `deriv` 7 | 35,306,376 | 35,306,376 |
> 
> - `rbtree` gains 10.6 %. At 20,000 keys its allocations fall from 495,692 to 248,462.
> - `deriv` does not gain.
> 
> **How I checked it**
> - **Pre-push:** green for the finishing commit. For the first commit alone, only the lowered digest was red, because its files were partly staged. The commit script then wrote the right digest.
> - **`tests/compiler`, both settings:** 1,317 tests ran and nine failed.
>   - Seven `*_keeps_its_box` tests now count fewer allocations. I recorded the lower numbers and changed the comments that gave the old ones.
>   - `drive_check_turn` passes when run alone.
>   - `registry_check_accepts_a_matching_entry` needs `ssh-keygen`, which this machine lacks.
> - **Rust side:** clippy, the specification tests and the unproved-index check are green.
> 
> **Different from the issue**
> - **Shorter-lived caller tree:** the issue expects new boxes there. That case does not arise: a value handed over by value is already built outside the task's block, so its boxes outlive the result. The test reads the results after the turns have ended.
> - **Extra fix, own commit:** a boxed part named with a Rust keyword (`E::Neg(type)`) stopped at rustc with NK1343 when it was put back. My change would have made that more common, so I fixed it first, with a test.
> 
> **Still makes new boxes**
> - A child lent to a function whose result is freed in one go, such as `T::Node(inc(l), v, r)`: only the box of `l` is reused, not those below it.
> 
> **Also broken, not fixed**
> - The checker accepts this, but rustc refuses it with NK1343, "cannot move out of a shared reference". Two separate `let`s work.
> 
> ```nika
> struct Sig { result: Vec[String]? }
> struct Con { signature: Sig? }
> 
> fn size(c: Con) -> i64 {
>   let r = (c.signature ?? return -1).result ?? return -2
>   return r.len()
> }
> ```
