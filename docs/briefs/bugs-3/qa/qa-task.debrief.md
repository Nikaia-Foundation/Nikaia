**(1) Cost:** waiting on checks: one `check --unproved-checks=error` of the compiler (163 s) and two `unproved.nika` runs (137 s, 128 s). The awk triage of NK1313 sites was wasted, since the red no longer reproduced.

**(2) Lookups:** the ledger's columns and location (`DIR/nikaia.unproved`), and that HEAD had moved past the checked commit `a33c08e71f`.

**(3) Checks:**
- Needed: the full `unproved.nika --check`.
- Wasted: the direct `check assets.nika`, and the `--package` run that the full run repeated.
- Not run: pre-push, clippy and tests, as nothing changed.

**(4) Change:** the QA task should say to compare the input's commit with `HEAD` first and, if they differ, rerun the red step before reading any code.

**(5) Issue:** complete (a QA run; there was no issue).

**(6)**
Fact: Core | A QA input names the commit it was checked on; if `HEAD` has moved past it, rerun the red step on `HEAD` before reading any code.

**(7)**
Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check [--package DIR]` compares with `DIR/nikaia.unproved`; `crates/nikaia-compiler/src` alone took 137 s and all three packages 128 s (2026-12-25, `ac17efe1dd`).
Fact: Ledger and bounds proofs | At `ac17efe1dd` (2026-12-25) `crates/nikaia-compiler/src` counted index 972, overflow 963 (ledger 968), division 3, pub-field 0.
