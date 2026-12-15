1. **Most cost:** two things. First, `switch.patch` no longer applied, so I had to rebuild it by a three-way merge before anything could be measured. Second, the per-instruction tracing: I wrote awk scripts that parse callgrind's `--dump-instr` files (compressed `fn=`/`cfn=` ids) and join them with objdump, and fixed them three times.
2. **Looked up:** how to make the 1brc input (`gen` from the brc-bench crate, not the whole of `brc.nika`), how to get proof counts (`check --bounds`/`--asserts FILE`), and the map test filters. The prior partial run's lost commit cost a `git log --all` search.
3. **Checks:** measure.nika (about 70 s per run, cheap), callgrind traces with line tables, bounds/asserts, 8 test filters, clippy on nikaia-std, fixpoint, pre-push. Wasted: the first test run, which overlapped a `map.rs` experiment (I re-ran it), and the u32 movemask try (no effect).
4. **Change:** make `measure.nika` check that `switch.patch` applies and stop with "remake switch.patch" when it does not. Better still, keep the hashbrown `map.rs` as a whole file in `benches/map/` rather than a patch.
5. **Issue gaps:**
   - `wrong I7`: it named naive's causes only; for word keys the cause was the out-of-line vacant insert.
   - `rules-gap`: no rule asks an issue to say the prior run's commit was not pushed.
   - `knowledge: Measuring | measure.nika needs target/brc-bench/measurements-1000000.txt, written by "CARGO_TARGET_DIR=target/brc-gen cargo build --release -p brc-bench --bin gen" then "gen 1000000 FILE 413"`.
6. **Traps:**
   - `Fact: Measuring | benches/map/switch.patch must be remade after every map.rs change (diff from the hashbrown map.rs to the working tree), or measure.nika stops with "N hunks FAILED".`
   - `Fact: Core | nikaia test and measure.nika build against the working tree's std, so editing map.rs while they run mixes versions.`
7. **For the map area:**
   - `Fact: Map table | Key files are crates/nikaia-std/src/runtime/table.nika, crates/nikaia-std/src/map.rs and benches/map/{measure.nika,switch.patch,README.md}; measure with "nikaia run benches/map/measure.nika [-- names]" (about 70 s for all seven).`
   - `Fact: Map table | On d1bbddd4 (2026-12-15), against hashbrown: knuc -3.6 %, churn -1.9 %, k-nucleotide -2.3 %, brc +1.4 %, 1brc +2.8 %, naive +1.9 %.`
   - `Fact: Map table | An OccupiedEntry holding its slot as a NonNull makes naive call bcmp once a row (+8.6 %, 2026-12-15); a number (index or byte distance) does not.`
