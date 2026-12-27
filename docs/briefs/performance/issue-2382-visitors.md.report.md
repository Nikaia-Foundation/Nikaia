Result: partial
Files: crates/nikaia-std/src/compiler/check_visit.nika crates/nikaia-std/src/compiler/lowered/check_visit.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: Checker walk: check_visit's preorder and block walks fill one list handed down, not two new lists per node
Body: check_visit_children/preorder/expr_blocks keep their signatures as wrappers over new `_into` forms; preorder and expr_blocks walk with one `waiting` stack and one reused `children` scratch list (children pushed reversed), so a node no longer allocates its children list and its recursive result; same order, same output. emit_walk.nika and check_visit_stmt* unchanged (the lower-std keep plan gives them `__keep`, see Found).
Part: #2382
Tests: callgrind `check --bounds scripts/gate.nika` 2026-12-05 HEAD+change: 946,421,849 -> 926,887,245 Ir (-2.1 %); direct __rust_alloc callers listed 1,109,696 -> 1,073,539; Place::allocate 225,988 -> 202,353; check_visit_preorder'2 44,694 -> 0; gate check exit 0; `nikaia test --project tests/compiler` 2782 passed, 0 failed; lower-std fixpoint clean
Gate: green
Deviation: visited_in_expr/visited_in_all (emit_walk.nika), check_visit_stmt/stmt_blocks and vc_calls_in not changed: the accumulator form there makes lower-std add a `__keep` parameter and rustc refuses the result (E0597/E0515 on `__keep_N`); the issue's half-the-allocator Done when is not reached
Found: false NK2106 on pushing a match-bound field into a list of borrows: `struct Arm { body: Tree }` `enum Tree { Leaf(i64), Arms(Vec[Arm]) }` `fn kids_into(t: ref Tree, mut out: Vec[ref Tree]) { match t { Tree::Arms(arms) => { for arm in arms { out.push(arm.body) } }, else => {} } }` gives error[NK2106] "`arm.body` is passed to `push`, which keeps it, but `arm` is only borrowed here" (help `arm.body.clone()`); it should be accepted since `out` holds `ref Tree` borrowed from `t` (the same element through `out.extend(one(arm.body))` is accepted); suspected check_arguments.nika `hands_over` site under `kept && !bound_view && !want.is_a_view()`: `want` is the unbound `T`, not `ref Tree`, and `read_field` exempts only text fields (check: print `want` there)
Found: lower-std keep plan gives `__keep: &'k tether::Keep` to functions filling a handed-in `mut Vec[ref Expr]`: with emit_walk.nika's visited_in_expr rewritten as `fn visited_in_expr_into(expr: ref Expr, mut out: Vec[ref Expr])` (and check_visit_stmt calling `check_visit_preorder_into(value, out)` on a match-bound `value`), every `_into` got `__keep` and rustc failed with 10 errors (E0597 `__keep_N` does not live long enough in check_function.rs, "'k must outlive 'a" in check_walks.rs, E0515 in keeps.rs); the same shape in a user program (`fn fill(t: ref Tree, mut out: Vec[ref Tree])` called from `match t { Tree::Pair{a,..} => fill(a, out) }`) lowers with no keep; expected: no keep, since nothing is owned; cause unknown, suspected buffers.nika keep plan / emit_function.nika `kept_lifetimes`
Needs: none
Changelog: Compiler: the checker's expression and block walks reuse one scratch list instead of allocating two lists per node (about 2 % fewer instructions on a gate check, #2382)
Issue: meets I1-I13; the visitor counts named in the comment were glibc blocks, now the task_block allocator, so the bar was read as __rust_alloc/Place::allocate calls
Friction: the accumulator form of emit_walk's visitors drew a lower-std `__keep` and 10 rustc errors only visible after a full cycle (about 3 cycles spent)
Reviewed: 9e9d5a692b0a0c2410e5c4e10b11c50d3b2677870b214f6521ee38bb93ff66e1
Pushed: local dac6404f96f59c3aea9f2cfcc246eed429028eae
Disk freed: probes and scratch binaries removed; cache 3.5G, / 6.7G free (83 %); new cache entries over 100 MB: rust-library-splice/a6c39a62 823 MB, rust-library-user/a6c39a62 888 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
