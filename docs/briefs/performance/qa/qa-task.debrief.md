**(1) Cost:** mostly waiting on the `fast` build (2m40s) with the ledger check, and then the perf gate's release build. On turns, it was finding what was filling the disk; one `ls -ld` over all the hash directories printed far more than I needed.

**(2) Looked up:** which parts of `target/` can safely be deleted, and that `perfgate` exits green when the count is over 2% but the per-token figure is within it.

**(3) Checks:** `ledgers.nika -- --check` and `perfgate.nika --only` (the five rows) were both needed, and none was wasted. I ran no `pre-push` or tests, as nothing changed, and left the work gate to the driver.

**(4) One change:** have the driver check free disk before the short checks and prune stale `target/{fast,release}/build/nikaia*` hash directories. A "No space left" red would then never reach QA.

**(5) Issue:** complete.

**(6)**
Fact: Core | A red short check whose log says `No space left on device` needs no code fix: check `df -h /`, delete `target/{fast,release}/build/{nikaia,nikaia-compiler,nikaia-std}/<hash>` directories older than a day, and rerun only the red steps (2026-12-25, 56c610d72e).
Fact: Core | The builder's end-of-run disk rule covers only `target/nikaia-project-tests`, while stale Cargo hash directories under `target/fast` and `target/release` took about 14 GB and nothing prunes them (2026-12-25).

**(7)** Fact: none
