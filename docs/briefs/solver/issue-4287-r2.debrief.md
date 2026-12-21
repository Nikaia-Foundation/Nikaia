1. **What cost the most:** getting the warm start to compile. Each compile went through `scripts/solver.nika compare`, about 1.5 min for the rod rebuild, because `nikaia check` needs a FILE. Holding the engine across turns first drew NK2305/NK1105: `x ?? return` over a lent field binds a view, which ADR-279 D10 does on purpose. A detour through `Option` fallbacks then ran into an NK1343 lowering defect. Profiling `pivot` instruction by instruction also took many turns and changed nothing.
2. **What I had to look up:** how `x ?? return` / `x ?? value` behave on fields (spec 10-nikaia-light.md:1696, ADR-279 D10); that `Option` has no `.take()`; where the rod binary lives and what arguments it takes (`--stats ENGINE FILE`, `new:cases=N`); that the seeds copy is at `packages/logic/tests/smtlib/`.
3. **Checks run:**
   - Useful: the package test with a filter, then the whole package (122 passed); a sweep of all 581 QF_LIA files, old rod vs new; one `compare` on the target file.
   - Wasted: the instruction-level callgrind of `pivot` (no change came of it); the case-budget probes at 45k-65k, which did not give a test that tells old from new.
4. **One change:** hand the brief the rod's command line (`$ROD --stats new:cases=1099511627776 FILE`) and a way to compile the package alone. That removes most rebuild turns.
5. **What the issue lacked:**
   - `wrong I7`: item (a) was already built (i64 rows, double-width fallback, big stage).
   - `broke I5`: the 300 ms and 30 % targets come with no reference run showing they can be reached by fewer pivots. The pivot share of the five slowest files was not stated either.
   - `knowledge: Core | an engine kept across calls is held as a Vec[...] handed out by pop/push, since a lent optional field gives a view (ADR-279 D10)`.
6. **Traps for the next builder:**
   - Fact: Core | `nikaia check` needs a FILE; to compile a package alone, build it through its tests or the solver rod.
   - Fact: Lowering | A string literal as a field fallback of a generic struct (`live.eng ?? Eng { th: "x", .. }`) draws NK1343, rustc wanting `.into()`; this is not yet filed.
7. **For the next builder in this area:**
   - Fact: Solver | 2026-12-20, a3481f780 plus 34d7ae5c5: cut_lemma_01_002 takes 40008 cases, ours 310 ms vs z3 95 ms; pivot is 55 % inclusive of 1.78 G Ir (merge loop of `sv_row_eliminate_into` 42 % of pivot self, gcd reduction 26 %).
   - Fact: Solver | Measure with `target/solver-rod/<hash>/solver_rod --stats new:cases=1099511627776 FILE`; on the 581 QF_LIA files at 10 s, 578 are solved and 0 wrong (2026-12-20, 34d7ae5c5).
