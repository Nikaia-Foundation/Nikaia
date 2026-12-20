1. **Most cost:** the waits on harnesses that never finish: 900 s on the issue probe, then 150 s caps on each variant. After that, about 6 turns went on the remaining `any_vec` dealloc failure. CBMC's trace printed no steps, and concrete playback ran out of memory twice.
2. **Looked up:** the kani-crate path (copied from a `tools/kani.nika` run); `List` → `PlacedVec` → `placed::free` → `Address` → `Where::Turn.deallocate`; the `QUICK`/`CURRENT` thread-locals; ADR-proof-kani-v1 D4 and its amendment; Kani's `any_vec` source and its `__rust_dealloc` model.
3. **Checks run:** the forget, plain and drop harnesses; the std-Vec, trivial-contract, stub-`free` and stub-`quick` harnesses, which settled the cause; the thread_local start-value test, which proved nondet-static; the reset experiment on a crates copy. Wasted: `--cbmc-args --trace` and the two concrete-playback runs.
4. **Change to the brief:** for a Kani issue, the brief should say that contract harnesses run with `--nondet-static-exclude`, so every static starts arbitrary. The stub-`quick` test would then have been the first one.
5. **What the issue lacked:**
   - `wrong I7`: the cause is Kani's nondet statics in contract mode, not a loop in the lookup.
   - `broke I2`: a contracted function that frees in its own body hangs too, so the defect is wider than the harness drop.
   - `knowledge: Probes | cargo kani --harness NAME matches every harness whose name starts with NAME, so give probe harnesses names that are not prefixes of one another.`
6. Traps the next builder will meet:
   - `Fact: Probes | Under kani::proof_for_contract every static, thread-locals included, starts nondeterministic (kani-driver passes --nondet-static-exclude), so runtime state a plain proof sees at its start value is arbitrary there.`
   - `Fact: Probes | Kani's -Z concrete-playback on a nikaia_std harness was killed for lack of memory twice on the 15 GB machine; bisect with #[kani::stub] instead.`
7. Facts for the Kani work area:
   - `Fact: Kani | A stub of a task-block private fn works once the scratch kani-crate's Cargo.toml gains task-block as a path dependency with features collect, tether, rayon: #[kani::stub(task_block::quick, my_quick)].`
   - `Fact: Kani | 2026-12-20 at 3a65f2aba, Kani 0.68.0: the issue probe without forget was killed at 900 s; with task_block::quick stubbed to its start values it verifies in 1.1 s; plain kani::proof in 1.2 s.`
   - `Fact: Kani | 2026-12-20 at 3a65f2aba: resetting CURRENT and QUICK at harness start (scratch copy) gives the issue probe a result in 1.6 s and g2 SUCCESSFUL in 22 s, but any_vec then fails 4 __rust_dealloc checks, not traced.`
