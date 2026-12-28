1. **Most turns:** the n-body attribution. callgrind_annotate stops at function level, and both runs spend 99.8 % of their instructions in `main`. My per-instruction histogram script took four tries: busybox awk has no `strtonum`, the PIE load base is 0x108000, the line after `calls=` is an inclusive cost to skip, and the count is the third field. Second: game.nika keeps only one Rust json `.callgrind.out` for small, large and deep (the last case run), so I had to count json-small again by hand.
2. **Looked up:** whether #3857, #3858 and #3859 were already closed; the issues filed from their `Found:` lines (#3864, #3865); the `bench-history` branch's `history.tsv`; the control rule in measuring.md; ADR-377 D9 and D12 on float lanes; the json package's `cut`. The brief could have handed me the open and closed cause issues of each row.
3. **Checks:** one whole `game.nika` run (2.5 min, cached builds), json-small counted again on both sides, the n-body instruction-mix comparison, the plain-Rust control, one probe of float `shuffle`. Wasted: reading yesterday's history first, which the 2026-12-15 fixes had made stale; the first awk and parser attempts.
4. **Change:** have the brief list each losing row's open and recently closed cause issues, from `gh api`, beside the latest `history.tsv` row. That alone would have saved about 10 turns.
5. **The issue:**
   - `broke I9`: *Done when* needs issues filed on GitHub, which a builder can only hand over as `Found:` lines.
   - `broke I4`: #1616 is still open while its fix sits on develop (bc535ee9e); the supervisor comment covered it, the state list did not.
   - `knowledge: Measuring | game.nika keeps one Rust json callgrind file for all three json cases, so json-small's Rust side must be counted again by hand.`
6. Facts:
   - `Fact: Measuring | A per-instruction count of a PIE binary from callgrind --dump-instr=yes needs 0x108000 subtracted to match objdump, the field after the line number, and the line after each calls= skipped.`
   - `Fact: Probes | simd's shuffle is refused on float lanes ("an integer lane's operation", ADR-377 D9), and shuffle_with (#3059) is integer-only too.`
7. Work area facts:
   - `Fact: Benchmarks Game | 2026-12-15 HEAD 12168d15d (0.0.1774): Nikaia counts more only on n-body 199.4/196.4, binary-trees 48.1/43.3 (#3864, #3865) and json-small 529.6/504.9; everything else is ≤1.00.`
   - `Fact: Benchmarks Game | n-body control (speed.nika's algorithm in plain Rust, [f64;4], x86-64-v3, opt 3, 1 cgu) counts 289.4 Ir a step (2026-12-15, 12168d15d).`
   - `Fact: Benchmarks Game | latest daily counts: git show origin/bench-history:history.tsv, the rows of the last date.`
