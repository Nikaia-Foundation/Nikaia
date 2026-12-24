1. **Most turns or time:** re-recording the book tests. Once the cheap tier runs first, Fourier-Motzkin decides their fixtures, so there was no search, no side file and no dump left to check. I needed an engine-only fixture. Finding the parity program, and the failed hunt for a compact refuted model (about 10 shapes), took the most turns. After that came three runs of pre-push at about 20 minutes each.
2. **Looked up:** where the cheap call has to sit in `proofs_ask_normal`, and how the trail and the trace are kept. The rule D7 sets for the memo key. Also that the engine never refutes (`RealModel` gives Unknown), so search refutations are written in the `n` form.
3. **Checks:**
   - Useful: the Pair program with `NIKAIA_BOUNDS_COUNT=1`, the 31 book-area tests, the fails-before runs on the old binary, the fixpoint and pre-push.
   - Wasted: trying option C before option B; the refuted-model shape hunt; the first pre-push run, which showed only its last 15 lines (the `derived` red was cut off).
4. **One change:** builder.md should say that pre-push's `derived` check needs `nikaia build` in each changed package, and that its `warnings` check can already be red on develop. To tell whether a red warnings count is yours, compare it against the census and `git blame`.
5. **What the issue lacked:**
   - rules-gap: the issue gave no list of tests whose fixtures the change would make cheap-decided (the book tests that need a search).
   - knowledge: Ledger and bounds proofs | Search refutations name `def#` variables and are written in the `n` form; only Fourier-Motzkin without preprocessing leaves compact `b`/`d` models.
6. **Traps:**
   - Fact: Core | Nikaia ranges `0..N` include N, so a loop meant to run N times is `0..N-1`.
   - Fact: Ledger and bounds proofs | A test that must reach the engine needs a question that Fourier-Motzkin and the fast paths cannot decide, such as the parity program (twelve numbers, each 1 or -1, never summing to 1).
   - Fact: Core | pre-push's `warnings` check counts whole trees against `docs/warnings.baseline`, so a red count can come from someone else's commit.
7. **Figures** (2026-12-20, commit aee87807):
   - Fact: Ledger and bounds proofs | On the Pair program, `check --bounds` with `NIKAIA_BOUNDS_COUNT=1` gave 179 book.cheap, 4 book.search, 7 book.unsearched (wip/issue-4044: 33 cheap, 26 search).
   - Fact: Ledger and bounds proofs | A 20-number parity program writes a side file over 4 KiB; 16 numbers give 4400 bytes, 24 give 6656.
   - Fact: Ledger and bounds proofs | On HEAD f59f63014, pre-push's warnings check is 18 over the census, from lines of commit 691993374 in bounds_proven.nika, bounds_walk.nika and package_graph.nika.
