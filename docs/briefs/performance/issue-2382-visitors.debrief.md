1. **Most turns:** first, the attempt to rewrite `emit_walk`'s visitors so they fill one list. lower-std then gave those functions a `__keep` parameter and rustc refused the result with 10 errors, which only showed after a full cycle. About 3 cycles went into it before I narrowed the change to `check_visit.nika`. Second, the false NK2106 on `out.push(arm.body)`.
2. **Looked up:**
   - How the keep plan works (`buffers.nika`, `kept_lifetimes` in `emit_function.nika`).
   - The NK2106 site in `check_arguments.nika`.
   - That allocation now goes through task_block's `Place::allocate`/`__rust_alloc`, not glibc. The issue's block counts came from DHAT/glibc and no longer apply.
3. **Checks run:**
   - callgrind before and after on `check --bounds scripts/gate.nika`.
   - The lower-std cycles.
   - `tests/compiler` (2782 passed).
   - pre-push.
   - **Wasted:** the DHAT run, which counts only glibc and is meaningless now, and two cycles on the `emit_walk` form.
4. **One change that would save the most:** the brief should say: "measure allocations as callers of `__rust_alloc` and `Place::allocate` in callgrind; DHAT sees only glibc since the task_block allocator (87a467d9e)". It should also warn that the keep plan can add `__keep` to functions that fill a list handed in.
5. **What the issue lacked:**
   - `wrong I5`: the issue's figures (87.8k, 69.3k, 55.4k glibc blocks) and its malloc share date from before task_block, and its "half the allocator" Done when is measured with a tool that no longer sees the allocations.
   - `knowledge: Lowering | in lower-std, a function that fills a handed-in mut Vec[ref Expr] can get a __keep parameter and break rustc, while the same shape in a user program does not`.
6. **Traps for the next builder:**
   - `Fact: Lowering | Rewriting a lowered visitor to fill a handed-in mut Vec[ref Expr] may draw a __keep parameter from the keep plan and E0597/E0515 in its callers: try the change on one function and run a full cycle before converting the rest.`
   - `Fact: Slices | out.push(arm.body) into a Vec[ref T], with arm bound by a for loop, draws NK2106 today; out.extend(one(arm.body)) is accepted.`
7. **For the next builder in this work area:**
   - `Fact: Performance | measure with callgrind on target/fast/nikaia check --bounds scripts/gate.nika and count direct callers of __rustc::__rust_alloc and Place::allocate; 2026-12-05 dac6404f: 926,887,245 Ir, Place::allocate 202,353 calls (before: 946,421,849 and 225,988).`
   - `Fact: Performance | the largest allocators left on a gate check (2026-12-05, dac6404f) are BTreeMap<Text> set clones (175k + 127k calls), Text::write_str 95k, Ty::clone 64k, visited_in_expr'2 32.5k, check_visit_expr_blocks 32k.`
