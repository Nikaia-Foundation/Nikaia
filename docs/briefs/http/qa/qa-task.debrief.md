1. **Cost:** waiting, not turns: the unproved listing took 2m44s, the ledger check 3m17s, and the test, clippy and `pre-push` call ran past 600 s.
2. **Look-ups:** the ledger gives only per-file counts, so I blamed each listed site against `origin/develop` to find the nine new ones.
3. **Checks:** `unproved.nika --check`, four `tests/compiler` filters, `lower-std`, fmt, clippy and `pre-push` all ran green. The only waste was a second clippy run, because `| head` had hidden the first one's exit status.
4. **Best change:** have `unproved.nika --check` name the sites that are new against `origin/develop`, not only the files that grew.
5. **What the input lacked:**
   - `knowledge: Ledger and bounds proofs | unproved.nika --check gives per-file counts only; save the --unproved-checks=error output and git blame each site against origin/develop to find the new ones.`
6. `Fact: Ledger and bounds proofs | A counter after an if inside a for loop is unproved; increment it inside the bounding if, or use .iter().enumerate(), where behaviour stays the same.`
   `Fact: Core | pre-push with compiler sources staged runs all the expectation tests (1092 on 2026-12-24), so run it in the background, apart from other long checks.`
7. `Fact: Ledger and bounds proofs | Files: scripts/unproved.nika and DIR/nikaia.unproved; measure with nikaia run scripts/unproved.nika -- --check, 3m17s on 2026-12-24 (c18767b0).`
   `Fact: Ledger and bounds proofs | List the sites with nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error, 2m44s and 23303 lines on 2026-12-24 (43b58aef16).`
   `Fact: Ledger and bounds proofs | nikaia-compiler/src stands at index 978, overflow 998, division 3 (2026-12-24, c18767b0).`
