**(1) Cost:** the check that lists the unproved sites (1m42s), then the lower-std, build and lower-std cycle. Overall the run was short.

**(2) Looked up:** only the site that grew. `unproved.nika --check` names the file and count, not the line, so I had to check `assets.nika` and compare by hand with the culprit's diff.

**(3) Checks:** `check --unproved-checks=error`, `unproved.nika --check`, the `proved` and `compound` test filters, clippy (run twice, the first output hid the result), fmt and pre-push. The `proved` filter (103 tests) was broader than needed for a one-line guard.

**(4) One change:** have the QA input name the unpushed commit that touched each file over its ledger (here 7a1fe32777 for `check_narrow.nika`), with the listing command's output for that file.

**(5) Issue lacked:** complete.

**(6)**
Fact: Core | A builder that adds `x + 1` on a value read from a map or list in `crates/nikaia-compiler/src` turns `scripts/unproved.nika -- --check` red unless the value is bounded where it is read (7a1fe32777, fixed by 05956648, 2026-12-26), so run that check before committing.

**(7)**
Fact: Ledger and bounds proofs | To list the sites behind a grown `unproved.nika --check` count, run `target/fast/nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` and filter for the named file; it took 1m42s (2026-12-26, at 7a1fe32777).
