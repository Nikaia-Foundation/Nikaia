1. **Most turns:**
   - The lowering defect with the false `__keep`. My first fix, made broadly inside `made_in_the_call`, drew false NK2305 refusals in 5 files and had to be narrowed to `makes_a_source`.
   - Getting the fix built took two extra cycles: the old binary mis-lowered my other change, so the fix had to be built first.
   - Two cycles overlapped because my wait loop's grep missed the end line.
   - A stale `lower-std` package cache cost a cycle before I found `NIKAIA_LOWER_CACHE_SALT`.
2. **Looked up:**
   - How keep inference decides: `takes_a_keep` and the plan in `buffers.nika`, with `made_arguments` and `stored_arguments`, and `check --tethers` to inspect it.
   - That `lower-std` caches the whole package (around `sysroot.rs` line 1440).
   - That `BTreeSet` has no `retain` (NK1171).
3. **Checks run:**
   - callgrind counts on `check --bounds scripts/gate.nika`, before and after.
   - `nikaia test --both-settings` with filters keep, coalesce, outside, sink, tether, bound, prove and method. `taint` and `visit` matched nothing, so they were wasted.
   - The new test against the unfixed compiler, then fmt and pre-push.
   - Wasted: the cycle with the broad fix, and the two overlapping cycles.
4. **One change:** builder.md should say that a lowering fix that a `.nika` change in the same run depends on is built first, alone, before the change goes back in; it should also name `NIKAIA_LOWER_CACHE_SALT` for a cache that looks stale.
5. **What the issue lacked:**
   - `rules-gap`: the issue gave no share per site of what is still left after the earlier rounds, so I re-measured everything.
   - `broke I6`: the ProverScope set clones need a design decision (shared or persistent sets). The issue did not say so up front.
   - `knowledge: Lowering | an argument written as x ?? return out was taken as a source the call makes, which gave the function a false __keep and rustc lifetime errors (fixed in 6a39ab5e).`
6. **Traps:**
   - `Fact: Lowering | lower-std skips a package whose inputs look unchanged even after the compiler's lowering changed; set NIKAIA_LOWER_CACHE_SALT=<word> to force a re-lower.`
   - `Fact: Lowering | a fix to the lowering that your own .nika change needs is built first with the change set aside, because the old binary mis-lowers the change.`
   - `Fact: Core | wait for a background cycle with an until-loop on a marker line written at its end, never on the grep of its output.`
7. **For the next builder in this area:**
   - `Fact: Performance | measure with valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/gate.nika, then sum the callers of __rust_alloc: 1,318,420 calls at 6a39ab5e (2026-12-06), down from 1,390,227.`
   - `Fact: Performance | the largest sites left at 6a39ab5e (2026-12-06): Place::allocate 166.7k (grown<i64> 79k, check_visit_children_into 36k), BTreeSet<Text> clone_subtree about 126k (ProverScope clones, needs a decision), write_str 80k (diffuse), Ty::clone 79k, visited_in_expr about 82k (waits for #3307).`
   - `Fact: Performance | key files: check_visit.nika, prover_calls.nika (prover_outside_block, OutsideSaved), prover_walk.nika (prover_join), ty.nika (method_index).`
