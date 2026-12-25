1. **Cost:** the builds (cycles of about 17 minutes once `proofs_answers.nika` changed) and a false `check.gate` lead: callgrind without the gate's environment showed 917 M against 1,136 M.
2. **Looked up:** how perfgate runs a row (`NIKAIA_FRESH_WALKS=1`, own `NIKAIA_CACHE_DIR`, bare env), and that x86 perf was skipped on develop's `ci/integrator` run.
3. **Checks:** perfgate, unproved, filtered `tests/compiler`, proof units, clippy, fmt and pre-push were useful. Wasted: the hash-map trial, and the cycle whose first `lower-std` ran on the develop binary I had left in `target/fast`.
4. **Best change to the QA brief:** for a red perf row, include a figure for `origin/develop`'s own compiler on that row and the exact command that reproduces the gate's count.
5. `rules-gap`: the input named neither develop's figure for the red row nor which unpushed commits could move it.
- `knowledge: Ledger and bounds proofs | A QA input's perfgate excess can be shared between develop and the lane, so measure develop's compiler before blaming a commit.`
6. `Fact: CI and caches | Callgrind on a compile row matches the gate only under env -i with PATH, HOME, NIKAIA_FRESH_WALKS=1 and a fresh NIKAIA_CACHE_DIR; without them the same binary gave 1,136 M and 921 M (2026-12-24, cac6661e70).`
- `Fact: Core | After building another tree's sources in the checkout (say develop's crates/), rebuild before lower-std, or the old emitter rewrites lowered/ and the build can fail.`
7. `Fact: Ledger and bounds proofs | check.gate counts 1,120,605,968 release, 38475.74 per token against a limit of 38495 (2026-12-24, 8d8dd67d).`
- `Fact: Ledger and bounds proofs | develop 42eb3277 counts 1,121,116,826 on check.gate (fast build, gate's environment, 2026-12-24); its row was recorded at 28158 tokens and the input is now 29125.`
- `Fact: Ledger and bounds proofs | proofs_book_for_worker and proofs_book_merge (proofs_answers.nika) copy every book map per parallel pass, so clone a map whole when the other side is empty; BTreeMap to HashMap did not help, at 1,131.9 M against 1,129.4 M (2026-12-24, cac6661e70).`
- `Fact: Ledger and bounds proofs | The named map gets no hits on gate.frozen but 3,948 on drive.frozen, so don't remove it on gate.frozen's evidence (NIKAIA_BOUNDS_COUNT=1, 2026-12-24, cac6661e70).`
