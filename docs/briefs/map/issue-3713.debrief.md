1. **Most time:** the first table run at 200,000 rows. It ran for 3½ minutes, then stopped at lehuyduc's rounding tie, which the README already documents. Running at 1,000,000 rows from the start would have saved that round. Reading `brc.nika` (978 lines) whole was the second cost.
2. **Looked up:** whether `HashMap(capacity: n)` exists (it does, #2114); that the README holds the method and no table; that the website page is fed by `--tsv`; that `fast-unsafe.nika` assumes fewer than 10,000 stations (it still holds at exactly 10,000); which `it` tests read `examples/1brc.nika`.
3. **Checks:** callgrind A/B (16 runs), `bench_brc` tests, 7 `it` modules (176 passed), full `brc.nika` at 1M rows, pre-push. Wasted: the 200,000-row table run. The `it` modules turned out not to depend on the map constructor.
4. **Change that would save most:** a brief for bench work should name the input size that passes the agreement checks (1,000,000 rows for brc).
5. **What the issue lacked:**
   - broke I5: "not worse on the 413 input" names no rule for metrics that move in opposite directions (ai1's D1 misses, naive.nika's mispredictions).
   - wrong I4 (*To build* item 4): "Update the README's table": the README has no table, it holds only the method.
   - rules-gap: the issue does not say which codegen-unit setting the hint is measured at.
   - knowledge: Measuring | callgrind's branch simulator keys its predictor by code address, so a layout change moves mispredictions in unrelated code (`memchr_aligned`).
6. **Traps:**
   - Fact: Measuring | `brc.nika`'s table run fails at 200,000 rows on lehuyduc's tie (#3470); check a table change at 1,000,000 rows.
   - Fact: Measuring | `brc.nika` reuses the human builds in `benches/brc/target/human`, so a rerun of the full table takes about 2 minutes.
7. **Work area (1BRC bench):**
   - Fact: 1BRC bench | `gen <rows> <file> 10000` writes the 10K-key input; `brc.nika` keeps it in `target/brc-bench/stations-10000/` (2026-12-13, 1deb359c).
   - Fact: 1BRC bench | 1M rows, 16 units, 10,000 stations, per row: naive.rs 941.3, naive.nika 427.4, ai1 378.2, ai2 207.5, 1brc.nika 237.7, fast 151.0, fast-unsafe 143.2 instructions (2026-12-13, run at 1deb359c).
   - Fact: 1BRC bench | the 413 hint on 413 stations: 1brc.nika 156,025,390 → 155,453,074 Ir per 1M rows; the other three save under 0.1 % (2026-12-13, Nikaia 06c2f960e).
