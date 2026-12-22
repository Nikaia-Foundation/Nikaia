1. **Most cost:** checking the order hypothesis in Nikaia. The variant in C's order got slower because LLVM packed two values into one 32-byte register, and I spent several turns reading the disassembly. A diagnostic build without the SLP vectorizer made every `Fixed` op scalar and showed nothing (285 ms).
2. **Looked up:**
   - how `game.nika` builds C (`gcc -O3 -march={cpu}`) and Nikaia (`nikaia.toml` `[build]` table, `--cpu=x86-64-v3`, `overflow-checks=off`);
   - that no C binary is kept under `target/game-bench`;
   - that `par_iter` is rayon (`crates/nikaia-std/src/par.rs`);
   - how `lookup` lowers (`simd.rs` `looked_up`, then byte_blocks `ssse3::lookup`).
3. **Checks run:** interleaved wall-time medians (1 vs 4 threads, n 3/10/12), callgrind `--branch-sim` at n 9, strace `-c`, objdump of the hot loop, the C early/late order variants, C built at x86-64-v3. Wasted: the no-SLP build, and the `splat(lane(0))` variant, which the prover refused.
4. **Change that saves most:** builder-facts should say that this host has no `perf`, so cycles can only be compared as interleaved wall ratios, and that a C variant is the cheap way to test a scheduling hypothesis.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the split, but one thread is already 1.26x slower.
   - `rules-gap`: item 1 asks for a per-cycle attribution that this host cannot give (no `perf`).
   - `knowledge: Measuring | C #6 for a one-thread run is `c6 -t 1`, and a Nikaia game binary is pinned to one core with `taskset -c 0`, since its pool size reads the affinity mask.`
6. **Traps:**
   - Fact: Measuring | No `perf` on the builder host; compare cycles only as wall-time medians of interleaved rounds, and test a latency hypothesis by reordering the C entry (same Ir and mispredicts, different time).
   - Fact: Measuring | `-C llvm-args=-vectorize-slp=false` makes every `simd::Fixed` op scalar (about 3.6x slower), so it cannot isolate an SLP effect.
7. **Benchmarks Game (fannkuch), for the next builder:**
   - Fact: Benchmarks Game | 2026-12-21, 0e8cc8604, n 10, one thread: C #6 66.1 ms, speed.nika 83.5 ms; four threads 21.3 vs 28.0 ms; n 12 one thread 9.11 s vs 11.09 s.
   - Fact: Benchmarks Game | 2026-12-21: C #6 with its next permutation moved behind the flip takes 10 % longer (68.4 to 75.3 ms) at equal Ir (25.71M vs 25.57M at n 9) and equal mispredicts (405k).
   - Fact: Benchmarks Game | 2026-12-21: speed.nika in C's order is 39.0 vs 27.6 ms at n 10, because LLVM carries `[first|flip]` in one ymm (`vpermq $0x44`, then `vinserti128`/`vextracti128` in each turn of the flip loop).
   - Fact: Benchmarks Game | 2026-12-21, n 3: start-up is 547k vs 266k Ir and 200 vs 69 syscalls (cgroup quota read twice), 4.0 vs 3.4 ms.
