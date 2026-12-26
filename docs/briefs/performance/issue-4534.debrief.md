1. **Cost:** C controls to trace the one-thread gap. LLVM's machine-sink explained clang's C (10 %) but gained nothing in `speed.nika`. Next came the long background runs, one wasted on a refused flag, and tracing why HEAD counted 86.7 instructions a permutation when `96fd6571f9` recorded 70.7.
2. **Looked up:** how `game.nika` builds each entry and where it puts the binaries, `select16` in `byte-blocks`, the pattern for a test at every CPU level, and `-t 1` for C #6 on one thread.
3. **Checks:** Miri and unit tests, `simd_*` and `bench_game` tests, perfgate, clippy, `lower-std`, pre-push, three `--time` runs. Wasted: the first test run (`--skip` refused) and clippy at x86-64-v3 (an older lint). `lower-std` was not needed, as no compiler `.nika` changed. **Correction:** my report says output was compared with C at n 0-10, but n 6 and 8 were not compared.
4. **One change:** builder.md should give a `nikaia test` line that works; `--both-settings --filter X --skip Y` is refused.
5. **Issue:**
   - `wrong I7`: a comment ruled the split out, but at n 10 it cost about 12 % of wall time.
   - `rules-gap`: the supervisor's 1.07x came from the lane, and nobody had recounted on `develop`, where `97c5decdfe` had raised the count.
   - `knowledge: Measuring | Wall time against CPU time per entry separates a bad split from slow threads.`
6. **Traps:**
   - `Fact: Measuring | After a lane merges, recount its figure on HEAD first: two commits that are each right can undo a gain together.`
   - `Fact: Core | nikaia test --both-settings --filter X refuses --skip (2026-12-23).`
7. **Next builder:**
   - `Fact: Benchmarks Game | fannkuch-redux speed.nika, x86-64-v3, n 10: 69.7 instructions a permutation, was 86.7 (2026-12-23, a98207bf and 9a99f1d7).`
   - `Fact: Benchmarks Game | Its wall time is 1.043, 1.057 and 1.069x C gcc #6 in three runs of game.nika -- fannkuch-redux --time (2026-12-23, 9a99f1d7).`
   - `Fact: Benchmarks Game | One flip a turn is about 2 % faster on one thread but counts 18 % more instructions, with no gain on 4 threads (2026-12-23, run of #4534).`
   - `Fact: Benchmarks Game | Key files: benches/game/fannkuch-redux/speed.nika, crates/nikaia-std/src/simd.rs, crates/unsafe/byte-blocks/src/lib.rs; one thread is user-pool = 1 in the NIKAIA_RUNTIME_CONFIG file.`
