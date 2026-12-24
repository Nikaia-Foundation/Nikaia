1. **Cost:** waiting on builds and `lower-std`, plus attributing `check.gate` by hand. That meant cold against warm cache counts, three old binaries, and a `develop` build in a worktree that then cost a second 6-minute rebuild.
2. **Lookups:** the gate judges *per token*, not the raw count. A cold count needs `NIKAIA_CACHE_DIR` empty and `NIKAIA_FRESH_WALKS=1`. A `bounds_walk.nika` change needs a `WALK_VERSION` raise. A list of unproved sites needs a diff against the merge base.
3. **Checks:** used were `unproved --check`, `perfgate`, the prover test filters, clippy and `pre-push`. Wasted were the `develop` build (its raw figure led me to think `develop` was red, which was wrong) and the `assets.nika` count's first 10 minutes in the foreground, though its result kept the lookup from being removed.
4. **One change:** have `qa-input.txt` name the failing row's per-token delta and limit, and say how to count it for one binary.
5. **Lacked:**
   - `knowledge: CI and caches | perfgate turns red on the per-token delta over 2%; a raw "count over 2%" line can still be green.`
   - `knowledge: Ledger and bounds proofs | unproved.nika --check gives only totals per file; to find the new site, run the same check on a git archive of the whole merge-base tree and diff the expressions.`
6. Traps:
   - `Fact: Core | A git worktree built into the shared target/ leaves cargo using its nikaia-compiler for HEAD's (E0425) until the .rs files are touched, so do not do it.`
   - `Fact: Core | Any change to bounds_walk.nika needs a WALK_VERSION raise in bounds_proven.nika (y for unchanged proofs), or pre-push walk-version is red.`
7. Work area:
   - `Fact: Ledger and bounds proofs | ProofsBook.named (proofs_answers.nika) answered 813,415 questions against 835,133 normalised on a check --bounds of assets.nika (2026-12-24, on 0e7fc2ddbd), and none on gate.frozen, so do not remove it on gate.frozen's evidence.`
   - `Fact: CI and caches | check.gate on x86: 1,107,307,359 instructions, +1.10% per token against the baseline (perfgate, 2026-12-24, c44c7a2f); SHA-256 keys for named had cost about 25 M.`
   - `Fact: CI and caches | check.gate counts about 911 M with a warm ~/.cache/nikaia and 1,139 M cold, same binary (2026-12-24, 0e7fc2ddbd).`
