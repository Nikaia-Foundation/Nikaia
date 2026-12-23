**(1) Cost:** reading history. `git log --oneline 8c7b5ba21..HEAD` crossed merge commits and printed hundreds of subjects; the rest of the run was short.

**(2) Looked up:** the `check.drive` row in `benches/perf.baseline`, how `perfgate --digests` works (`--only`), and which merge parent carried which digest. The brief's input named the red row, but not the earlier digest commit's history on the other side of the merge.

**(3) Checks:** `--digests` (one row, then all), a `check --bounds` diff of `develop`'s and HEAD's `drive.nika`, and `pre-push`. None wasted; the all-rows run repeated only two cheap rows.

**(4) One change:** have the driver add to `qa-input.txt`, for a red digest, the row's value in each merge parent. That would have shown at once that the merge kept `develop`'s line.

**(5) Issue:** `complete`

**(6)**
Fact: Core | A merge of `origin/develop` into a queue that changed the same `benches/perf.baseline` digest line keeps only one side's digest, though the merged source matches neither: after the merge run `nikaia run scripts/perfgate.nika -- --digests` (`--only check.drive` takes about 6 s).
Fact: Core | `.split(..).collect().len() - 1` is proved by `check --bounds`, but `.split(..).count() - 1` is a checked site (#382), so a warnings sweep that swaps them changes `check.drive`'s output (2026-12-23, 42d110f5).

**(7)** `Fact: none`
