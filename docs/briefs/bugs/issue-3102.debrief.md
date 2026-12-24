1. **Most time:** waiting. The logic package's first test build took about 50 s per run, and the `lower-std`, build and clippy cycle took minutes. Turns were also lost on two test drafts: an `f"{why}"` hole for an enum (NK1201), and a lambda with a non-`mut` parameter, which raised NK1343.
2. **Looked up:** where `lg_check` and `Overflow` live, and that the logic package is lowered into std (it is in the facts, under *Lowering*). I also had to learn that pre-push's `derived` check needs `nikaia build` in `packages/logic`. Nothing told me that before it went red.
3. **Checks run:**
   - the probe in a scratch copy, before and after the fix;
   - all 56 logic package tests;
   - `lower-std` with the old and new binaries, plus a fixpoint build;
   - fmt, clippy, and pre-push twice.

   The first pre-push was wasted, because the stale ledger made it red. The fixpoint build was probably needless, since the second `lower-std` changed nothing.
4. **One change:** a facts line saying that a change to `packages/*/src` needs `nikaia build` in that package, and its `nikaia.derived` and `nikaia.lock` committed.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the LIA or simplex step. The cause was `lg_compare` and `lg_sub` in `logic_lia.nika`, while the formula is being read in, before any search.
   - `broke I5`: the probe was not a whole program. It lacked the `match` arms and the scaffolding of a test in a package copy.
   - `knowledge: Probes | a package's test copy is cp -r packages/X/{nikaia.*,src,tests} to the scratchpad plus nikaia test --filter NAME there; the package's own tests/ is where a test that uses that package goes, not tests/compiler/tests/.`
6. **Traps the next builder will meet:**
   - Fact: Lowering and lower-std | A `.nika` change in `packages/logic` needs `nikaia build` in `packages/logic`; commit the `nikaia.derived` and `nikaia.lock` it rewrites, or pre-push's `derived` check is red.
   - Fact: Probes | A lambda that changes a parameter whose type comes from a `fn(T)` must be written `fn(mut x)` against `fn(mut T)`; without `mut` the checker accepts it and rustc refuses it (NK1343), not NK1138.
   - Fact: Probes | An enum such as `LgUnknown` goes into an f-string as `{why:?}`; a plain `{why}` is NK1201.
7. **Next builder in this area (logic solver):**
   - Fact: Solver work | The reference LIA solver reads comparisons in `lg_compare` and `lg_linear` (`packages/logic/src/logic_lia.nika`); Overflow comes from there or from `lg_eliminate`'s checked_mul (2026-12-06, 050cc1c7).
   - Fact: Solver work | The whole logic package test run in a scratch copy took several minutes, 56 tests (2026-12-06, 050cc1c7).
