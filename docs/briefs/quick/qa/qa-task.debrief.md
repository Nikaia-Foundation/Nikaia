1. **Time:** about four compiler rebuild cycles (15–20 min each) spent tracing the `rod` ledger red, ending in no commit because the next round's log no longer showed it. A reverted wrong fix, a run on a half-built binary and a failed lowering added to it.
2. **Lookups:** the `NIKAIA_BOUNDS_COUNT` counters, how `--locked` treats a dependency's `nikaia.proofs` (D22, #4401), how `drive_tests_once` runs changed tests, and that `nikaia test` uses its own cache directory.
3. **Checks:** useful were the fresh-copy `rod --locked` runs and `ledgers --refresh`, which showed it was not merely out of date. Wasted were the early "cold cache" runs of `drive_cleanup` that only emptied `XDG_CACHE_HOME`; `pre-push` passed.
4. **Best change:** the driver should keep a failed test's standard error and exit code in `suite.log`, and the QA brief should say to check first whether a red from an interrupted round still stands.
5. **Issue gaps** (the work order was the QA input, not an issue):
   - `knowledge: CI and caches | suite.log keeps only a failing program test's standard output, so an exit 101 carries no cause.`
   - `knowledge: Core | nikaia test sets its own cache directory, so a cold run needs NIKAIA_CACHE_DIR, not only XDG_CACHE_HOME.`
6. **Traps:**
   - `Fact: Core | Wait for a background build's completion notice before using target/fast/nikaia; a changed lowered file does not mean the binary is rebuilt.`
   - `Fact: Core | lower-std refusals also print as "Error: error[NK…]" and exit 1, so check the exit code before building.`
7. **Work area:**
   - `Fact: Ledger and bounds proofs | NIKAIA_BOUNDS_COUNT=1 prints logic::sv_count events (book.left, book.search, book.unsearched); a cold rod build took about 4 min (2026-12-23, around 44d89733dd).`
   - `Fact: Ledger and bounds proofs | At 44d89733dd, rod --locked missed 6 entries while an unlocked build left logic/nikaia.proofs unchanged; three "proved st:" entries failed to read back (2026-12-23, cause not found, not rechecked on 71c4d232).`
