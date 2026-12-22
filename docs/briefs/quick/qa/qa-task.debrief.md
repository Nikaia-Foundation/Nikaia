1. **Time and turns.** Finding the cause cost the most. I measured two saved binaries with callgrind, diffed their function counts, then ruled out `prover_walk` and the checker commits before landing on `Text::push_str` called from `String::from("")`. Two builds of about 4 minutes each came on top of that. The first build tried `#[inline(always)]` and changed nothing.
2. **Look-ups.** The brief's `qa-input.txt` path differs from the real one. I had to find the perfgate command and its work directory (`target/perfgate/bin/brc`), and the `target/bins/<sha>` binaries. Nothing told me that develop's own merged commits can be the cause. Nothing said which `perf.baseline` rows came from a halved recording.
3. **Checks.**
   - Useful: callgrind on three binaries, the perfgate rows, the `task-block` text unit tests, clippy.
   - Wasted: the `inline(always)` build and measure, and a first function-diff script whose parsing was wrong.
   - Missing: the Miri check, because `cargo-miri` is not installed.
4. **One change to the brief.** Add: "when perf rows are red, callgrind the saved binaries in `target/bins/` before and after each merge commit, and diff them per function (`callgrind_annotate`) before reading any source." That would have cut the 25 or so turns spent reading sources.
5. **What the issue lacked.** `complete`. This was a QA brief with no issue. The input did not say whether `origin/develop` itself was red on perf, and I did not check it either.
6. **Traps.**
   - Fact: Core | `perfgate` check.* counts are about 25 % higher than a plain `valgrind check --bounds FILE` (621M against 494M for chain), so compare binaries with the same method, never against the baseline figure.
   - Fact: Core | `scripts/check-unsafe-crates.sh` needs `cargo-miri` on nightly, which is not installed here, so report the Miri check as a deviation.
   - Fact: Core | a pure codegen regression of a few percent after a dependency pin move shows as a function that used to be inlined and now appears as its own symbol; look for the empty or constant-argument call the optimizer stopped folding.
7. **Topic section.**
   - Fact: CI and caches | perf rows (2026-12-22, HEAD ce2dc1a06): `check.chain` was 509.87M and became 494.03M with the `from_str_in` empty test, against 493.70M at b51c0cef0 (callgrind of `check --bounds benches/sum-chain.nika`).
   - Fact: CI and caches | `brc.nikaia` was 16,458,673 and 16,469,318 (2026-12-22), baseline 16,120,481; 82 % of it is `winnow_grammar_rt::rt::accepted`, so it follows the grammar pin moves, not the compiler.
   - Fact: CI and caches | `target/perfgate/bin/brc` plus `NIKAIA_RUNTIME_CONFIG=target/perfgate/brc/runtime.toml` and `measurements.txt` reproduces the brc row under callgrind in about 1 minute.
