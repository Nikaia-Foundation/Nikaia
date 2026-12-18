1. **Most cost:** one wasted build cycle. I fixed only the emitter, as the issue suspected, then found the checker records no `wide_calls` on the `?.` path. Reading `check_core_a_safe_call` before the first build would have shown it. After that, three flaky "settings disagree" reach tests cost three single-test re-runs.
2. **Looked up:** how `?.` is checked. `check_core_method` hands a `T?` receiver to `check_core_a_safe_call` in `check_core_call_on.nika`, which skips the tail of `check_core_method_called`. Also the `Wide` test layout (`wide_*_is_exact_at_the_edges`). One line in the issue would have covered both.
3. **Checks:**
   - Useful: the issue's probe, the fails-before run on `$NIKAIA_OLD`, the `wide_` filter, the `safe` and `reach` filters, clippy, pre-push, the fixpoint digest.
   - Wasted: the first cycle's test run (emitter fix only), and the three single re-runs of the flaky tests.
4. **Change that would save most:** builder.md could say: "for a lowering defect, `nikaia lower` the probe and grep that the fact the emitter reads (`wide_calls`, etc.) is recorded for the node, before the first build." Lowering the probe and reading the fact would have shown that both sides were missing.
5. **What the issue lacked:**
   - `wrong I7`: it suspected only `emit_core_safe_method`. The checker's `check_core_a_safe_call` never calls `wide_method` either, so both sides needed the fix. Its own "check whether check_core_wide records wide_calls for a SafeMethod" hint was right, but it was not checked.
   - `knowledge: Lowering and lower-std | A `?.` over a `T?` is checked by check_core_a_safe_call (check_core_call_on.nika), not by check_core_method_called, so a per-method hook in the latter (wide_method, simd results) misses `?.` calls.`
6. **Traps for the next builder:**
   - `Fact: Lowering and lower-std | In a `?.` arm the emitter binds `__nikaia_it` by value or by reference depending on lent_reaches, list reads and held reaches; `*Borrow::<T>::borrow(&__nikaia_it)` reads a Copy value out of either.`
   - `Fact: Core | A parallel `nikaia test --both-settings --filter reach` can report "settings disagree" for prover tests that pass when run alone; re-run a failure alone before blaming your change.`
7. `Fact: none`
