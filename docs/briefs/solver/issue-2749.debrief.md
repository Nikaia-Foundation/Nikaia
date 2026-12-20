1. **Most time:** working out the 0.2–0.3 % extra instructions on the i64 path (four callgrind runs, an empty-arm experiment, reading the list layout). Second: finding that `solver.nika run` drops the rod's stderr, so my first trace showed nothing.
2. **Looked up:** how to run the kept rod binary directly (`solver_rod --stats new:cases=N,big_budget=M FILE`), that `big_budget` can be set from the engine string, that `target/smtlib` must be fetched first, and that `packages/logic` is also lowered into `lowered/logic/`, so it needs a `lower-std`.
3. **Checks:** the issue's probe (before and after), a trace of every `big_unknown()`, budget and cases runs, a fails-before run of the new simplex test, filtered tests, the whole package twice, `lower-std` plus its fixpoint, pre-push, and callgrind on 2 small files and on LassoRanker. Wasted: the first package run, overlapped by an experiment edit; the grep for `pub enum SvStep` across `target/`; the `fmt` scan, since the package is not in fmt style.
4. **One change:** a facts line saying the rod hides stderr, so a trace needs the kept binary run directly, and that `big_budget=`/`cases=` are engine parameters, so trying a budget needs no edit.
5. **What the issue lacked:**
   - `wrong I8`: "ends unsat" does not follow from the To build list. Past the Farkas step the BigInt stage spends `big_budget`; with 100× the budget it ends `unknown (cases)`.
   - `wrong I7`: `narrow()` was half the cause. `sv_sx_lemma_of`'s i64 sum also overflows on multipliers that fit (980 times in this file).
   - `broke I8`: "i64 count unchanged" gives no tolerance, and a new `SvStep` variant moves rustc's inlining by 0.2–0.3 %.
   - `knowledge: Scripts | the logic package is not in nikaia fmt style, so only your own lines are wrapped.`
6. **Traps:**
   - Fact: Probes | `scripts/solver.nika run` drops the rod's stderr; run `target/solver-rod/<newest>/solver_rod --stats new:cases=N FILE` to see a temporary `eprintln` trace.
   - Fact: Core | A change to `packages/logic/src/*.nika` needs `lower-std` (it writes `compiler/lowered/logic/`) and commits the package's `nikaia.contracts`, `nikaia.derived` and `nikaia.proofs`.
7. **Solver lane:**
   - Fact: Solver | `target/smtlib` is not there in a fresh checkout: `nikaia run scripts/solver.nika -- fetch` builds it in about 1 min (453M, 519 qflra files).
   - Fact: Solver | Engine parameters `new:cases=N,big_budget=M` go to the kept rod binary; `big_budget` defaults to 50,000,000 (`sv_strategy.nika`).
   - Fact: Solver | LassoRanker Fig1 4-piece at a38b1eac2 (2026-12-06): `unknown (overflow) 11061` at `big_budget`, 23.46G Ir (HEAD 70f0d5081: 9561, 15.97G); with `big_budget=5e9` it ends `unknown (cases) 16384` in 6.2 s.
   - Fact: Solver | i64-path reference counts at a38b1eac2 (2026-12-06), callgrind: `sal/carpark-Carpark2-ausgabe-6` 347,699,341 Ir, `carpark-Carpark2-t1-2` 82,978,601 Ir (HEAD 70f0d5081: 346,968,994 and 82,710,695).
