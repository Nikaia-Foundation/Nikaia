1. **Cost:** little. The one slow step was running `check --unproved-checks=error` over the compiler and then `unproved.nika`. The turns went on finding that both red steps were already fixed after the checked commit.
2. **Lookups:** that the lane's HEAD (`0449e4f2c9`) was 6 commits past the checked `43abb4e46a`, and that `d87f6022cb` had already re-recorded the three tests.
3. **Checks:** the three own-place filters, `check_walk`, `lowered_digest` and `unproved.nika --check --package crates/nikaia-compiler/src` were all useful. The raw `check … --unproved-checks=error` run (23,000 lines) and the no-op `cargo build` were wasted. I did not run clippy, fmt or pre-push, since I changed nothing.
4. **One change:** the driver should put `git log <checked sha>..HEAD --oneline` at the top of `qa-input.txt`, or skip QA when the red steps already pass at HEAD.
5. **Missing from the input:**
   - `rules-gap`: it did not say that HEAD had moved past the checked commit.
6. Fact: Core | A QA input may judge a commit older than the lane's HEAD, so run `git log <checked sha>..HEAD` and rerun the red steps at HEAD before looking for a cause.
7. Fact: Ledger and bounds proofs | `target/fast/nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src` checks one package's ratchet alone; on 2026-12-24 at `0449e4f2c9` it read index 978, overflow 989, division 3, pub-field 0, `current`.
