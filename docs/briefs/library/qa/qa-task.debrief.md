1. **Most time:** waiting on builds: the `lower-std`/build/`lower-std` cycle, the `unproved` count (`check assets.nika` took 2m28s) and the test/clippy/pre-push run. Finding the cause was quick.
2. **Lookups:** which of `maps.nika`'s reported sites were new. The check log gave only per-file counts, so I ran the full check and matched line numbers against the commit's diff.
3. **Checks:** `unproved --check`, the two map tests at both settings, clippy, `fmt` and pre-push. I ran clippy twice because my `head -10` cut off its result line.
4. **One change:** when `unproved.nika -- --check` is red, have it print the `file:line` sites of each grown file, so QA skips a 2.5-minute rerun.
5. **Brief gaps:**
   - `knowledge: Ledger and bounds proofs | unproved.nika --check prints counts per file only; the sites come from "nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error", about 2.5 min.`
6. `Fact: Core | A change to crates/nikaia-compiler/src/*.nika runs "scripts/unproved.nika -- --check --package crates/nikaia-compiler/src" before the commit: each new index read or sum without a guard turns the lane's mark red (886a97b441, fixed in f2278f91bb).`
7. - `Fact: Ledger and bounds proofs | Prover-accepted guards: "return if at < 0 || at >= xs.len()" before a loop-counter read, and for a sum on an indexed field, bind it to a local, test the bound, then assign (2026-12-26, f2278f91bb).`
   - `Fact: Ledger and bounds proofs | crates/nikaia-compiler/src ledger: index 968, overflow 958, division 3, pub-field 0 (2026-12-26, f2278f91bb).`
