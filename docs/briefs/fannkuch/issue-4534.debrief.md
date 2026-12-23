1. **Most cost:** attributing the one-thread gap: an assembly harness with 9 variants, 6 C kernels and noisy timing rounds. A count of `speed.nika` at n 9 on the first turn would have shown the regression at once (29.58M against the 24.06M in #4551's report). The longest wait was the filtered tests, about 9 minutes.
2. **Looked up:** `par_iter`'s `piece:` option (Part II 12.6) and how rayon splits, how `game.nika` builds each entry, that `perfgate.nika` has no CPU level, and which commit brought `mask_of`.
3. **Checks:**
   - Useful: interleaved timings, callgrind before and after, brc with both masks, the new test on the unfixed `std`, three `--time` runs.
   - Wasted: two sysroot builds from `97c5decdf` and its parent (no `hint` module there), a first `check --bounds` count on a cold cache, and `cargo test -p nikaia-std --lib simd`, which matches no test.
4. **Saves most:** for a performance issue, have the brief say: recount the last report's figure on HEAD first; if it differs, look at the merges since before tracing anything.
5. **What the issue lacked** (from the rules quoted in my brief; I did not open `docs/issues.md`):
   - `wrong I7`: the 2026-12-21 comment ruled the split out, but it costs about 1.09x at n 11.
   - `rules-gap`: the last comment's 1.07x names no commit, so nothing showed that it predated the merge.
   - `knowledge: Measuring | A figure from before a merge of develop into a lane is recounted on HEAD before the remaining gap is traced.`
6. **Traps:**
   - `Fact: Measuring | The first check --bounds under callgrind may run on a cold cache (1,112M against 831M instructions, 2026-12-23), so count each binary twice, in alternating order.`
   - `Fact: Measuring | An old std from git archive cannot build today's speed.nika when it lacks a module the program uses; copy HEAD's crates and revert only the suspected lines.`
7. **Benchmarks Game, for the next builder:**
   - `Fact: Benchmarks Game | 2026-12-23, e953a8d5: speed.nika against C #6 is 1.072, 1.043 and 1.042 in three back-to-back --time --runs 15 runs at n 10, with 69.7 instructions a permutation at x86-64-v3.`
   - `Fact: Benchmarks Game | 2026-12-23, e953a8d5: one thread at n 11 is 1.036x C #6; in a gcc C kernel, undoing C's outer unroll by two costs 4.6 % (fastest runs), a likely but unproven source of the rest.`
   - `Fact: Benchmarks Game | The perf gate counts fannkuch-redux only at x86-64 (the byte path), so count a simd change by hand with nikaia build --cpu=x86-64-v3 (2026-12-23, e953a8d5).`
