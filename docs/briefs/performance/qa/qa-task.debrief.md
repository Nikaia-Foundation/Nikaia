1. **Cost.** The first ten or so turns went on listing the briefs directory and reading the earlier QA step reports. After that, working out why perfgate showed 1164M while plain callgrind showed 506M and 582M. The cause was `NIKAIA_FRESH_WALKS=1` plus perfgate counting both the `summary:` and `totals:` lines of each callgrind file. Then I measured the older fast binaries in `target/bins` with fresh walks.
2. **Lookups.**
   - How perfgate counts a row (the `count()` function and its env).
   - Which binary `{nikaia}` is.
   - When the short checks started running the `check.*` rows (414db422b).
   - Which `target/bins/<sha>` binaries exist.
   - The brief could have named the rows' measure command and the fresh-walks switch.
3. **Checks.**
   - `perfgate --only check.chain`, which reproduced the red.
   - Callgrind runs with fresh walks, and per-function diffs of 537b40b8 against 385382f4.
   - `perfgate --only brc.nikaia --bless`, and `commit.nika` (dry run, then real).
   - Wasted: the first callgrind runs without `NIKAIA_FRESH_WALKS`, and the `fast` and `release` runs I made before reading perfgate. I did no `pre-push`; it is a one-line `perf.baseline` change.
4. **One change.** Have `qa-input.txt` say whether each red perf row was already over its baseline at an earlier commit (a "red since" line). The driver would get that from earlier `suite.log` files. It would have shown at once that `check.gate` was not this batch's doing.
5. **What the issue lacked.**
   - `knowledge: Core | perfgate counts under NIKAIA_FRESH_WALKS=1 and sums both callgrind summary and totals lines, so a count is twice the Ir of a plain callgrind run.`
   - `rules-gap`: no rule asks a QA brief to say when a perf row was last green on the basis in question.
6. **Traps.**
   - `Fact: Core | The check.* perf rows recorded on 2026-12-03 are x86 baselines that no short check ran until 414db422b, so a red there may long predate the batch.`
   - `Fact: Core | A callgrind of the same compiler without NIKAIA_FRESH_WALKS=1 gives about 7 % less than perfgate's half-count, because kept walks are used.`
7. **Next builder, in CI and caches / perf.**
   - `Fact: CI and caches | Measure: NIKAIA_FRESH_WALKS=1 valgrind --tool=callgrind target/bins/<sha>/nikaia check --bounds benches/sum-chain.nika. Figures, 2026-12-21: 560.7M at 537b40b8 and 582.1M at 385382f4, against a baseline of 541.2M (the recorded 1,082,438,762 halved). The same command on scripts/gate.nika gives 1030.9M and 1091.5M against 680.8M.`
   - `Fact: CI and caches | Commit 385382f4 (one worker on its own thread) costs about 4 % (chain) and 6 % (gate) in allocator and memo work, 2026-12-21.`
   - `Fact: CI and caches | brc.nikaia re-recorded to 32,664,892, 2026-12-21, at 385382f4 plus the working tree.`
