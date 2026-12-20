1. **Most time:** the interrupted whole-package `nikaia test`, which I then had to rerun. Also, my first idea (cap at the bounds the case starts with) failed and cost a full rod pass of about 1m45. And the rod hides stderr, so I had to find its built binary to read my trace.
2. **Looked up:** how to call the rod binary (`target/solver-rod/<key>/solver_rod --stats new FILE`), how to name HEAD's rod binary (the oldest key in `target/solver-rod/`), and that a package's known tests live in `packages/logic/tests/known/`.
3. **Checks:**
   - Useful: the probes on the rod, the run with the cap raised (it settled the cause), the trace, the fails-before run, `--known`, and the whole package once.
   - Wasted: one full rod pass on my wrong first fix. A trace first would have shown that rounds grow.
4. **One change:** builder.md or the facts should say that `nikaia test --known` moves a passing test at once. So the fails-before run comes first, with the fix taken out, and the known test is committed before the fix is applied.
5. **The issue:**
   - `wrong I7`: it said HEAD proved the real 1000-RC file. HEAD's rod gives `unknown (bounds)` there.
   - `broke I5`: the probe was described in prose, not given as a file or snippet. I had to rebuild the generator from the text.
   - `knowledge: Core | the rod's stderr is swallowed; run target/solver-rod/<key>/solver_rod --stats new FILE directly to see a trace`.
6. Traps:
   - Fact: Core | `nikaia test --known` moves a known test that passes into `tests/` at once, so run fails-before and commit the known test before the fix is in the tree.
   - Fact: Core | a package build rewrites its `nikaia.contracts`, `nikaia.derived`, `nikaia.lock` and `nikaia.proofs`; they belong in the same commit as the change to the package's source.
7. Work area:
   - Fact: Solver | `lg_eliminate`'s cap is `lg_bounds_limit` (the budget, or 4× the case's own bounds) in `packages/logic/src/logic_lia.nika`; an N-voter Referendum net peaks at about 7N bounds from 3N (2026-12-20, f3115091).
   - Fact: Solver | Referendum-PT-1000-RC-00 is proved in 11.1 s with the rod binary; before the fix it gave up `unknown (bounds)` after 7.7 s (2026-12-20, f3115091 against 20542be5).
   - Fact: Solver | `nikaia run scripts/solver.nika -- run --timeout 60 DIR` over the 16 SMPT Referendum files solves all 16 (2026-12-20, f3115091).
