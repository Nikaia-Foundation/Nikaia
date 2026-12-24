1. **Most time:** waiting on the two `lower-std` runs and on pre-push's `expectations` step (1035 tests). Each outlasted a 10-minute wait, all for six one-line edits.
2. **Lookups:** `scripts/unproved.nika`, to learn whether a count below the ledger passes (it does, `--refresh` lowers it), and which of the listed sites were new. The red output already named the two files.
3. **Checks:** ratchet, 10 `call_spread_*` tests, clippy and pre-push were all useful. Clippy added little, since only lowered Rust changed. The full `check --unproved-checks=error` listing took about 2 minutes and was needed for the line numbers. My first wait used `tail --pid` and simply timed out.
4. **One change:** have the builder's cheap checks include `scripts/unproved.nika -- --check` whenever a `crates/nikaia-compiler/src/*.nika` changes. The issue-2636 report lists build, tests, clippy and pre-push but not this check, which is why the batch went red.
5. `complete`
6. `Fact: Core | A changed crates/nikaia-compiler/src/*.nika or std .nika runs "nikaia run scripts/unproved.nika -- --check" before the commit: pre-push does not, and the driver's short checks turn red on one new unproved site (2be197b018, 2026-12-24).`
7. `Fact: Ledger and bounds proofs | "nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error" lists each site with file and line, in about 2 minutes (58f83805, 2026-12-24).`
   `Fact: Ledger and bounds proofs | crates/nikaia-compiler/src counts index 985, overflow 1001, division 3, pub-field 0, in nikaia.unproved (58f83805, 2026-12-24).`
