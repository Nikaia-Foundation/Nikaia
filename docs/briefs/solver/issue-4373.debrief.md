1. **Most cost:** mapping where `pivot`'s cost goes. I added trace lines, swept settings, ran callgrind, then disassembled by address. Next came three QF_LIA runs: the first was a wrong A/B, because `run --timeout 10` still stops at the 1024-case budget.
2. **Looked up:** how rod settings are passed (`new:cases=N,name=value`, applied after the pick). Where the lattice pick and `sv_strategy_simplex` live. That `--engine` refuses settings. The exact QF_LIA command behind the "578 at 10 s" figure (`run --cases 1099511627776 --timeout 10`). That `backtrack` already keeps the basis.
3. **Checks:**
   - Useful: callgrind on 01_002, the 46-seed sweep, the whole package twice, the new test against the old pick, and QF_LIA at 10 s old against new.
   - Wasted: the two 1024-case QF_LIA runs, the `--engine` A/B (refused), and the trace-based pivot totals, which did not match the search's own count (11172 against 10528).
4. **Change that would save the most:** the brief should give the exact QF_LIA command with `--cases` and the baseline figure's commit, and say that an A/B of settings needs a source edit, because `--engine` takes no settings.
5. **What the issue lacked:**
   - `wrong I7`: candidate 1 (keep the basis across a backtrack) is listed as open, but `backtrack` already keeps the basis.
   - `broke I5`: "578 solved at 10 s" names no command; the default `run --timeout 10` gives 507.
   - `knowledge: Core | a package test reaches the pivot count only through the stats line of sv_line_stats(…, true), which before d016a8370 had no pivots counter.`
6. **Traps for the next builder:**
   - `Fact: Core | solver.nika -- run --timeout 10 still stops at the build-time 1024-case budget; add --cases 1099511627776 for a 10 s figure.`
   - `Fact: Core | rod settings (new:name=value) override the strategy pick, so a single file is A/B-tested through the rod's engine argument, but solver.nika --engine refuses settings.`
7. **For the next builder in this area:**
   - `Fact: Solver performance | cut_lemma_01_002 at 3bcd1c7eb: 1,769,713,745 Ir, pivot 55.2 % inclusive, about 320 ms; at d016a8370: 1,092,097,808 Ir, pivot 46.42 %, 10528 search pivots, 188-219 ms (2026-12-20).`
   - `Fact: Solver performance | measure command: valgrind --tool=callgrind target/solver-rod/<hash>/solver_rod new:cases=1000000000 target/smtlib/qflia/seeds/unsat-cut_lemma_01_002.smt2.`
   - `Fact: Solver performance | pivot self cost is dense merging in sv_row_eliminate_into (3.5M entries, about 60 Ir each) plus the gcd pass in sv_row_reduced (15 %); there are no more pivot-rule gains to find (2026-12-20, d016a8370).`
   - `Fact: Solver performance | QF_LIA at 10 s, run --cases 1099511627776 --timeout 10: 578/581 solved, 0 wrong, PAR-2 1766.1 at d016a8370 against 2017.9 on the old pick (2026-12-20).`
