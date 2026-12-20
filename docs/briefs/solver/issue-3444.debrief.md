1. **Most time** went on full `lower-std` runs (about 4–5 min each, eight in all) and a delta-debug over 2,733 trace lines that made no progress. Both came from one blind spot: I copied `nikaia.proofs` without its `nikaia.proofs.d/` side directory. A warm lowering cache also undid my refreshed book twice in the tree. After the interruption, a merge on `develop` meant one more full cycle.
2. **Looked up:**
   - ADR-270: D19 with its 2026-11-30 amendment (traces, `--search-unproved`) and D4 (certificates over 4 KiB live in `nikaia.proofs.d/`).
   - `--bounds-trace` prints nothing without `--bounds`.
   - The lowering cache: `proofs_recorded`/`proofs_keep_recorded` in `proofs_answers.nika` and `tools_inputs` in `sysroot.rs`.
3. **Checks:**
   - Useful: the uncached and `--search-unproved` runs on a `git archive` copy, the reduced `lsp_uri_path` scratch sysroot, the fails-before run of each new test, the fixpoint `lower-std`, the eight touched tests, clippy and pre-push.
   - Wasted: the delta-debug, the first `--bounds-trace` run without `--bounds`, and two tree cycles undone by the stale cache.
4. **One change:** builder.md should say that a book is `nikaia.proofs` plus `nikaia.proofs.d/`. It is copied, diffed and committed as one unit, and `lower-std` on a copy needs both.
5. **What the issue lacked:**
   - `wrong I7`: the cause was neither the fact budget, the ledger cache nor the simplex; the side file of the `proved @` entry was never committed. "64 asked" counts axioms and ledger facts on top of the 32 nearest.
   - `rules-gap`: an issue about a lost proof could be asked to hold the `nikaia.proofs` diff between the good and the bad commit (here a dropped `proved @` line).
   - `knowledge: Lowering and lower-std | --bounds reads no book, so it can say proved where the lowering adopted a trace that leaves the check unproved.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A "proved @" line in nikaia.proofs points to nikaia.proofs.d/<key in hex>; copy and commit that directory with the book, or a checkout without it lowers the check unproved.`
   - `Fact: Lowering and lower-std | To test a changed book, lower a git archive copy with a fresh NIKAIA_LOWER_CACHE_SALT; before 0dfa2a7e a warm cache ignored entries the book had gained.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | Key files: proofs_answers.nika (proofs_book_read, proofs_recorded, proofs_keep_recorded), bounds_proven.nika (bp_walk_adopted), sysroot.rs (tools_inputs, lower_std).`
   - `Fact: Ledger and bounds proofs | An uncached lower-std of std, or lower-std --bounds --bounds-trace FILE:LINE, took about 4 min each on 78daa4eb0 (2026-12-07).`
