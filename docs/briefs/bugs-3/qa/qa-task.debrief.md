1. **Cost:** four background build, `lower-std` and check cycles of 5–11 minutes each. One was wasted because I guessed the guard form (`k < len &&`) before probing it.
2. **Looked up:** how `perfgate` counts (`NIKAIA_FRESH_WALKS=1`, bare environment), that `origin/develop` had moved with a new `check.gate` row, and how cache `prune` evicts.
3. **Checks:** useful were both-binary callgrind, the ratchet, the two script tests, the `keep` filter, `it`, pre-push and the digest test. Wasted: the release-against-fast callgrind without fresh walks. Not rerun after the merge: `perfgate`.
4. **Brief change:** have the driver merge `origin/develop` before the short checks, or have the QA brief say first to check whether `develop` already fixes a red step.
5. `rules-gap`: the QA input did not say that `origin/develop` was 16 commits ahead with a changed `perf.baseline`.
6. Fact: Core | A shared test cache over `NIKAIA_CACHE_LIMIT` evicts whole entries during a suite run, so a red step about a missing cached `std` is checked against the cache size first (2026-12-23: 4.1 GB under a 2 GB limit).
6. Fact: Core | For a red `check.gate` or ratchet in a QA round, compare `git show origin/develop:benches/perf.baseline` before profiling.
6. Fact: Core | `commit.nika` refuses a `lowered/` file without `lowered.rs`, so a fix made during a merge should be committed with its digest, not after the merge commit has taken it.
7. Fact: Ledger and bounds proofs | An index from `enumerate()` needs `k >= 0 && k < xs.len()`, and in `keeps.nika` even that in one `&&` condition with `xs[k]` stayed unproved, while `match xs.get(k)` leaves no site (2026-12-23, d8fd86478b).
7. Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check` names the file that grew; `check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` lists its sites in about 3 minutes (2026-12-23, d8fd86478b).
7. Fact: CI and caches | `perfgate` counts differ from a bare callgrind run: `check.gate` is 871 M without `NIKAIA_FRESH_WALKS=1` and 1,088 M with it (2026-12-23, 233538f52b).
