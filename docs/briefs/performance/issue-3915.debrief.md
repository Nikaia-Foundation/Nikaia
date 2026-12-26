1. **Most cost:** working out why `measure.nika` printed 9,994 stations on the table side (about 6 turns: tracing cargo's mtime check and `nikaia build`'s `cargo-fresh` record). After that, five experiment builds of about 1.5 minutes each, whose results pointed in different directions per workload.
2. **Looked up:** where the lowered table lives (`crates/nikaia-std/src/runtime/lowered/table.rs`, not `src/lowered/`), how to turn on line tables (`debug = "line-tables-only"` under `[build.x86_64-linux]`), and which hashbrown is built (0.17.2 in the registry). No ADR was needed.
3. **Checks:** `measure.nika` three times (the first two were wasted on the stale `std`); per-instruction callgrind of naive and 1brc on both sides (useful); four scratch-copy experiments (needed to show item 2 cannot be met); `pre-push` twice. No `lower-std` or compiler build was needed, since no `.nika` source in the compiler or `std` changed.
4. **Change that would save most:** a ready per-instruction script in `benches/map/`: it would parse the `--dump-instr` file, annotate `objdump`, and group instructions by how often they run. That grouping lined the two sides up in one step, and I wrote it from scratch.
5. **What the issue lacked:**
   - `wrong I7`: "register pressure around the compare" was not marked as suspected. Per instruction, the search loop holds the same values on both sides; the extras sit in the row loop outside it.
   - `broke I5`: Done when asks for counts under hashbrown with no measured lever behind it; #3913's bound already showed a lengths-only compare is above hashbrown.
   - `knowledge: Measuring | a std copy under target/ must be extracted with fresh file times, or cargo reuses an older build of a changed file and nikaia's cargo-fresh record keeps the binary.`
6. Traps the next builder will meet:
   - `Fact: Measuring | callgrind per instruction needs debug = "line-tables-only" in the probe's [build.x86_64-linux]; then addr2line -i -e BIN 0xADDR gives the inline chain down to the lowered .rs line.`
   - `Fact: Measuring | a callgrind --dump-instr parser must read function names from cfn= lines too, or functions first named as callees count nothing.`
7. For the next builder in this area:
   - `Fact: Map table | nikaia run benches/map/measure.nika -- naive 1brc brc (2026-12-15, aed805a6c): brc 294,800,332 / 298,973,999, 1brc 149,489,191 / 153,701,078, naive 370,131,301 / 377,184,499 (hashbrown / table).`
   - `Fact: Map table | naive's row loop (2026-12-15, aed805a6c) counts 222,436,390 on the table side against 215,403,120 on hashbrown: 4 extra instructions a row outside the probe, about 3 a compared key inside it.`
   - `Fact: Map table | likely on find's eq (2026-12-15, aed805a6c): naive 374,617,263, 1brc 158,755,902; the branch weight alone does not close the gap.`
