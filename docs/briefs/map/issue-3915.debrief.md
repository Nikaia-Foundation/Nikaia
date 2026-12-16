1. **Most time:** waiting for builds. Each variant rebuilds std at opt-level 3, which took 4–6 minutes with four builds in parallel; I counted 24 variants. After that, tracing naive's regression into LLVM IR: `nikaia build` swallows `-Cremark`, so I built a hand-made cargo project around the generated `bench.rs`.
2. **Looked up:** hashbrown's exact `find_inner` and `BitMaskIter` (the 0.17.1 source in the cargo registry); that `with_key!` makes six probe copies while the hashbrown side builds its entry per arm; that 1brc needs a relative input path; and the `.cg` format with `--dump-instr`, for my own annotator.
3. **Checks:** callgrind on brc, 1brc and naive per variant was all useful. Wasted: the first 1brc run (absolute path, empty output), two variants that failed on `unsafe_code`, and the first remarks build through `nikaia build`, which printed nothing. I ran pre-push once; there was no code to test.
4. **One change:** the brief or the README should ship a table-side-only harness: copy std, patch it, build one workload, count it. Every run of this lane rebuilds that by hand. A list of the variants already counted would also have spared me the A, F and integer-address rows.
5. **What the issue lacked:**
   - `wrong I7`: it puts the cause in values the compare holds live across the probe. The counts point at the entry's distance for brc, and at a GVN alias miss in `lines()` for naive.
   - `rules-gap`: the issue's background tests one change at a time. No rule asks an issue to say which combinations were tried, and the full hashbrown mirror had never been counted.
   - `knowledge: Measuring | nikaia build drops rustc remarks; LLVM's notes need cargo rustc on target/nikaia/gen/<pkg>/<pkg>.rs with RUSTC_BOOTSTRAP=1 -Zremark-dir.`
6. Traps:
   - `Fact: Measuring | A std copy's map.rs edit that adds an unsafe block needs #[allow(unsafe_code)] on that fn, or every program build stops at NK1343 "usage of an unsafe block".`
   - `Fact: Measuring | examples/1brc.nika opens its input under Dir("."), so it must run from the input's directory with a relative name, or it counts 0.46 M and prints nothing.`
7. For the next builder in this area:
   - `Fact: Map table | 2026-12-16 on 6c63769e7, table side brc/1brc/naive: as applied 298.93/153.67/377.18 M; hashbrown 294.80/149.48/370.13 M; A+C+P16 300.31/150.73/370.78 M; plus slot-pointer entry 295.21/150.44/393.39 M (benches/map/README.md, last section).`
   - `Fact: Map table | The slot-pointer entry costs naive 23 M because GVN treats and_modify's stores through the 10-input phi of slot pointers as clobbering lines()' CharSearcher, so bcmp runs every row (2026-12-16, 6c63769e7).`
   - `Fact: Map table | Key files: crates/nikaia-std/src/runtime/lowered/table.rs find, map.rs entry_in/gap_of/at_gap and with_key!, simd.rs SetBits; measured with nikaia run benches/map/measure.nika -- brc 1brc naive.`
