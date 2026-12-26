**(1) Cost:** waiting on one full cycle (two `lower-std`, the build, `unproved --check`, 173 element tests, about 8 min), then clippy and pre-push (about 6 min). Finding the cause took only a few turns.

**(2) Looked up:** which unproved index was new (the log named the file and counts, not the line), and whether short checks stop at the first red step (read in `scripts/drive.nika`; they don't).

**(3) Checks:** `unproved.nika --check` was the one that mattered. The element tests, clippy (no hand-written Rust changed) and pre-push with expectations all passed; the rules require them, though clippy added little here. I ran no separate fails-before check, since the red step was already in the log.

**(4) One change:** have the driver put the unproved site new against `origin/develop` (file:line and source line) into `qa-input.txt`, not only per-file counts.

**(5) The issue (here the QA input):**
- `rules-gap`: the log gave `check_core_leaves.nika index 2 (ledger 1)` without saying which of the two sites was new.

**(6)**
Fact: Ledger and bounds proofs | `state.findings[state.findings.len() - 1]` adds an unproved index site that turns `unproved.nika --check` red, which the builder cycle and pre-push do not run; pass the value into the function that builds the finding instead (51f5c282, 2026-12-25).

**(7)**
Fact: Ledger and bounds proofs | `target/fast/nikaia run scripts/unproved.nika -- --check` is the measure; `crates/nikaia-compiler/src` stood at index 970, overflow 964, division 3, pub-field 0 (51f5c282, 2026-12-25).
