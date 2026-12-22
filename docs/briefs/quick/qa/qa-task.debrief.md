**(1) Cost.** Reproducing a failure that never recurred: two full 116-test batches, the forced-pruning runs and the reading of the cache code.

**(2) Lookups.** The driver's exact test command and cache setting (`drive_tests_once` in `scripts/drive.nika`), and how the cache locks entries (`crates/orchestrator/src/cache.rs`).

**(3) Checks.** Useful: the single test, the two full batches, `fmt`, pre-push and the commit dry run. The four `--filter perfgate` loops and the three 1 MiB-limit runs found nothing.

**(4) One change.** The QA template should say that a red test which passes alone gets one run of the driver's batch; if that passes too, add the diagnostic and end `partial`.

**(5) Issue.**
- `rules-gap`: the input held only the stdout diff, with no stderr from the failed gate call, so the one red run could not be diagnosed.
- `knowledge: Scripts | drive_tests_once runs the short checks as nikaia test from tests/compiler, with a copy of the compiler in target/drive-<pid>/ and NIKAIA_CACHE_LIMIT=2G.`

**(6) Traps.**
- `Fact: Scripts | A script test that prints only a child's stdout loses the cause when the child dies, so it should print stderr when stdout is empty.`
- `Fact: Every run | A background command ending in grep -q reports "failed, exit 1" when every test passed, so read the output before judging it.`

**(7) Topic.** `Fact: none`
