1. **What cost the most:** one wasted build cycle, about 10 minutes. I passed `element`, a view into `walk.state`, to a helper alongside `mut walk`. `lower-std` accepted it and rustc then refused it (E0502). The second cost was a placement slip: my first edit put the new helper between `prover_for`'s doc comment and the function, and I had to move it.
2. **What I had to look up:**
   - That the prover never reads `whole_loops` (only the bounds walk gets it); for a `for` element it reads only `whole_lets` at the statement's start.
   - That `check_core_stmt.nika` left whole-number elements out of `whole_lets` on purpose: the filter was `!is_whole_number`.
   - That a range counter must not be marked loose, because it is stated with its bounds later in `prover_for`.
   The brief could have named `check_core_stmt.nika` alongside `prover_for`.
3. **Checks:** the old-binary probe and its variants (literal list passes, `while` index passes, `for` and `.iter()` fail), two build cycles, a fixpoint build, two soundness probes (no guard, upper guard only), the new test with `--both-settings`, the filters bound, guard, element and prove, and pre-push. None was wasted except the first cycle that failed in rustc.
4. **One change:** builder.md could say: "don't pass a view of a `mut` argument's state next to that argument; copy a scalar out of it first." That would have saved the failed cycle.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | the prover gets a for element's type only through whole_lets (keyed by the for's span.start), which check_core_stmt.nika filled only for text, list and struct elements.`
   - Apart from that, the issue's suspected cause was right and its probe reproduced as written.
6. **Traps:**
   - `Fact: Lowering and lower-std | a view of a mut-lent parameter's field (`walk.state.whole_lets.get(..)`) passed to a call next to `walk` passes lower-std but fails rustc with E0502 (NK1343 in a user program); pass a copied scalar instead.`
   - `Fact: Ledger and bounds proofs | an untainted index is proved by the bounds walk (whole_loops), a tainted one (from cli) by prover_walk; a probe built from literals passes and hides a prover gap.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | a for binding enters the prover's scope.ints in prover_walk.nika prover_for (range, enumerate, and since a2bed7f0 2026-11-22 a whole-number element via prover_whole_element); its type comes from check_core_stmt.nika's for-element whole_lets block.`
   - `Fact: Ledger and bounds proofs | measured 2026-11-22 at a2bed7f0: nikaia test --filter prove 156, bound 86, guard 56, element 94 programs, all green.`
