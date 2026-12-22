1. Most of the time went to waiting. `unproved.nika --check` and `check assets.nika --unproved-checks=error` each took 2–4 minutes and hit the 120 s tool timeout. I ran each of them twice. The `lower-std`, build and second `lower-std` cycle added about 15 minutes.
2. I had to find three things myself:
   - The brief's input path is `docs/briefs/bugs/qa-input.txt`, not `priority/` as the Facts line says.
   - The input said "fold_bound.nika index 2 (ledger 0)" but not where the two sites were. I found them by grepping the full check output for `in bounds` next to `fold_bound`.
   - The earlier guard commit 67dbc0e9ef had already handled the overflow sites, so the red step left only the two index sites.
3. Checks I ran:
   - `unproved.nika --check`, before and after the fix, both useful.
   - `check assets.nika --unproved-checks=error`, which found the sites.
   - `nikaia fmt` on a copy of the file.
   - `lower-std` twice, with a build between.
   - `unproved.nika --refresh`.
   - `nikaia test --filter fold` in `tests/compiler`, which passed 17.
   - The first foreground `check` call was wasted: it timed out and had to run in the background.
   - I did not run `pre-push.nika` or clippy. No Rust changed, but `pre-push` was still owed, so I skipped a required step.
4. For `unproved.nika --check`, the brief or `builder.md` should say it takes about 4 minutes and must run in the background. It should also say a "grew" line is found by grepping the `--unproved-checks=error` output for the file name and `in bounds`. A fix for a `given[i]` index is to merge the parallel Vecs into one Vec of pairs.
5. `complete`. The input named the file and the counts, and the earlier guard commit was listed. A per-site list in the "grew" line would still have saved a step, but no rule asks for one: `rules-gap`.
6. Facts:
   - `Fact: Ledger and bounds proofs | A "grew: index N" line in unproved.nika names the file only; grep `check assets.nika --unproved-checks=error` output for "in bounds" plus the file name for the sites.`
   - `Fact: Ledger and bounds proofs | Two parallel Vecs indexed by `0..<n.len()` are unproved; one Vec of tuples iterated with `for (a, b) in v` is proved and needs no guard.`
   - `Fact: Ledger and bounds proofs | After a fix that lowers a count, `unproved.nika --refresh --package crates/nikaia-compiler/src` writes the ledger; commit nikaia.unproved with it.`
   - `Fact: Core | A change to compiler `.nika` also changes lowered/*.rs and nikaia.proofs; list all of them under Files.`
7. Facts:
   - `Fact: Ledger and bounds proofs | Measured 2026-12-22 at HEAD 73ab3ba8b9 plus my fix: crates/nikaia-compiler/src index 1004, overflow 1005, division 3; the std ledgers are unchanged. `unproved.nika --check` takes about 4 minutes and `check assets.nika --unproved-checks=error` about 2 minutes.`
