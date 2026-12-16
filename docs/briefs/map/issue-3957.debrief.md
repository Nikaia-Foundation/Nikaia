1. **Most time:** waiting on callgrind. Each variant meant a fresh std build plus counting six workloads, about 10–25 minutes per run. The G and H rounds (`u16` walk from a `u64` state, or in a const-generic struct) cost two runs plus a line-table run before K showed what actually mattered.
2. **Looked up:** how #3915 built P16 (only prose in the README), how `@likely` lowers (`cold_path` block), where the manifest's `debug = "line-tables-only"` goes, the allowed lane counts (ADR-377 D2), and that the PIE addresses map 1:1 to `nm`.
3. **Checks:** `measure.nika` twice (baseline and applied), 14 variant runs, clippy, fmt, the `simd` filter tests, pre-push, the lower-std cycle. Wasted: the baseline `measure.nika` run (my own hashbrown side would have done) and the first clippy run, which stopped on a failure already red on `develop`.
4. **One change:** `measure.nika` should take a `--variant PATCH` option, applied to the table side's std copy, and count only the table side. Every map issue rebuilds this as a scratch script.
5. **What the issue lacked:**
   - `rules-gap`: the patches for A, C and P16 from #3915 (the README only describes them).
   - `knowledge: Measuring | measure.nika rebuilds std for every workload, so a 7-workload run takes about 25 min and a variant is best counted on the table side only.`
   - `wrong I7`: P16 is not "a u16 walk" in general. It only pays when the iterator state is itself a `u16` struct. A `u64` state narrowed in `next` (G) and a const-generic struct with a `u16` field (H) counted the same, both raising every workload.
6. **Traps:**
   - Fact: Core | `cargo clippy --all-targets -D warnings` was red on develop from ac7e6937 (`@likely` lowers a block calling `core::hint::cold_path`, newer than std's rust-version 1.88), now allowed in nikaia-std's runtime lint list.
   - Fact: Measuring | the box's awk is mawk (no `strtonum`), so a callgrind `--dump-instr` parser needs its own hex conversion.
7. **For the next builder in this area:**
   - Fact: Map tables | 2026-12-16, af86857f: `nikaia run benches/map/measure.nika` gives table/hashbrown knuc 144.35/149.36 M, churn 15.65/16.18, brc 294.43/294.80, 1brc 151.95/149.50, naive 311.93/313.07, k-nucleotide 380.75/389.70.
   - Fact: Map tables | 2026-12-16, c618081b2 plus A+P16 (the applied form, before af86857f): 1brc's 2.4 M gap is the row loop's remaining length kept on the stack, not in a register (`slice/mod.rs:3054`, winnow `find.rs:92`), plus `vacant_insert_out` running out of line (0.29 M).
   - Fact: Map tables | 2026-12-16, measured on c618081b2 before the change, so the k-nucleotide cost is against that baseline: adding C (A+C+P16) brings 1brc to 150.44 M but costs k-nucleotide 8.8 M and leaves brc 0.41 M over hashbrown.
