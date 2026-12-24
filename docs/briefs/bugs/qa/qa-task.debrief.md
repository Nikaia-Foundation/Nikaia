1. **Time:** the `lower-std` and build cycle (over 10 minutes, past the foreground limit), then the first `--unproved-checks=error` check (1 min 46 s). I also wasted one turn when `nikaia fmt` reformatted unrelated parts of `buffers.nika` and I had to restore and reapply.
2. **Lookups:** which commit added the sites, and the new lines among all refusals. The input named the files and counts, but not the commit or the sites.
3. **Checks:** `unproved.nika --check`, the `views_` tests, clippy and `pre-push` were all useful. None was wasted.
4. **Brief change:** for a red ratchet, `qa-input.txt` should list only the new refusal sites (file:line, diffed against `origin/develop`), not just the counts.
5. **Issue:** `rules-gap`: the input lacked those new sites and the commit that added them.
6. Fact: Core | A red `unproved.nika --check` is often cleared by guarding the raw call result (`if first < 0 || held < first { continue }`) before subtracting, and reusing `held` instead of adding the offset back (c86f9fe9, 2026-12-23).
   Fact: Core | `nikaia fmt` on `buffers.nika` rewrites many lines you did not touch (108 changed lines against 13 of mine, 2026-12-23, c86f9fe9), so don't run it blindly on that file.
7. Fact: Ledger and bounds proofs | `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` lists every compiler site in 1 min 46 s; at c86f9fe9 (2026-12-23) the counts equal the ledger: index 985, overflow 1004, division 3.
