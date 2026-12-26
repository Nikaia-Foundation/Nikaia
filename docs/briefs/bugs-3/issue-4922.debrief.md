1. **Most time:** three full cycles. A `lower-std` that proves `view_changes.nika` again takes about 6 minutes, and the first cycle ran past 10 minutes. The second cycle only reworded a function call's lambda refusal, and the third was the separate `ref` fix.
2. **Looked up:** the walkers in `check_visit.nika` (own blocks against deep blocks), `frame_pattern_names`, `lends_with` in `lends.nika`, and the `Entry` rows of `std.contracts`. The brief could have named the first two.
3. **Checks:** about 40 probes on the old binary, `test --known` twice, pre-push twice (1102 and 1103 expectations), clippy twice, filters `lambda`, `retain`, `entry`, `lent`, `change`, `view`, `_ref_`, and `it` nk2305. Wasted: the filters `lambda`, `lent` and `change` ran twice. My loop over `packages/` printed nothing, and I did not check that it found a manifest, so it proves nothing.
4. **Best change:** have `builder.md` say that refusal wording and the neighbour shapes (`let v = ref w[1]`, a lambda before the `mut` argument) are settled before the first build. That would have saved one cycle.
5. **Issue lacked:**
   - `knowledge: Lowering and lower-std | vc_reads_path in view_changes.nika took a lambda's own parameter for the outer variable of the same name until 3c2e05ea, which refused correct programs.`
   - Otherwise `complete`: the suspected cause was right.
6. **Traps:**
   - `Fact: Lowering and lower-std | check_visit_expr_blocks returns the blocks of all nested expressions, so a walk that respects scopes takes check_visit_own_blocks_into and recurses through the children itself.`
   - `Fact: Lowering and lower-std | Entry's methods take self by value, so a rule in view_changes.nika that gives an entry step the map's root must keep it out of the keep-self hand-over, or the map counts as moved.`
   - `Fact: Probes | let v = w[1] and let v = ref w[1] are different nodes (Index and Unary Ref), so a view probe tries both.`
7. **Same area next:**
   - `Fact: Views and changes (NK2305) | Key file crates/nikaia-compiler/src/view_changes.nika: vc_call_at gathers a call's reads, vc_receiver_lent judges methods, vc_view_beside_mut judges functions, vc_view_of decides what a let views.`
   - `Fact: Views and changes (NK2305) | Measure with nikaia test --filter view (463 tests), lent (217), change (119) and lambda (110) in tests/compiler, all green 2026-12-24 on the tree of 59e28397.`
   - `Fact: Views and changes (NK2305) | Still NK1343 on 2026-12-24 at 59e28397: m.entry(3).or_insert(m.len()), and e.push_str(w[1]) after let mut e = w[0].`
