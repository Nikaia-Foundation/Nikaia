**(1) Cost:** waiting on the builds. The `lower-std`/build cycle ran in the background, and pre-push with `expectations` (1135 tests) pushed one call past its 600 s timeout. The fix itself was one line.

**(2) Lookups:** only which of the three listed `buffers.nika` index sites was new. `git blame -L` on each settled it.

**(3) Checks:** `unproved-checks=error` over `assets.nika` (about 2 min) was needed to find the site. `lower-std`, the build, `unproved.nika --check`, the `viewed` and `keep` filters, clippy and pre-push all passed. I ran clippy twice because my `head` filter cut off its result behind the manifest warnings. The second `cargo build` was a no-op.

**(4) Change:** have `unproved.nika --check` name the sites added since the ledger, with file and line, instead of only the per-file count. That would save the 2-minute check and the blaming.

**(5) Lacked:** `rules-gap`: the input gave the count per file (`buffers.nika index 3 (ledger 2)`) but not which site was new.

**(6)**
Fact: Core | Filter clippy output with `grep -E '^error'` only, because the cargo manifest and grammar `warning:` lines fill a `head` before any result shows.
Fact: Core | Start `pre-push.nika` with staged compiler sources in the background, on its own, since its `expectations` step can take the call past 600 s.

**(7)**
Fact: Ledger and bounds proofs | When `unproved.nika --check` says `grew`, run `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` (1m58s, 2026-12-25, c1422453ef) and `git blame` the listed lines to find the new site.
Fact: Ledger and bounds proofs | The walk does not carry `names.len() == 1` through a boolean such as `own`, so repeat the length condition in the guard around `names[0]` (506e96b7, 2026-12-25).
