**(1) Cost:** little overall; the one long step was the test run (58 s for the test), and finding the eviction took about five calls through the input, the test, `cache.rs` and the drive script.

**(2) Looked up:** the cache pruning rule (`orchestrator/src/cache.rs`, `NIKAIA_CACHE_LIMIT`), and the earlier fix for the same eviction, a comment in `tests/it/examples.rs`.

**(3) Checks:** the one fixed test, `cargo fmt`, clippy and pre-push. None was wasted; I did not reproduce the race or run the test against the unfixed code.

**(4) One change:** have `qa-input.txt` state the effective `NIKAIA_CACHE_LIMIT` and the test cache's size next to the red step.

**(5) Issue lacked:**
- `knowledge: Core | A test that compares files in target/nikaia-project-tests between two builds can lose them to another test's prune when NIKAIA_CACHE_LIMIT is small.`

**(6)**
- `Fact: Core | A Rust test that needs a cache entry to survive between two nikaia runs gives them a cache of its own, not target/nikaia-project-tests, which other tests prune to NIKAIA_CACHE_LIMIT (d9d1f9d8, earlier the example-packages test in tests/it/examples.rs).`

**(7)**
- `Fact: CI and caches | On 2026-12-25 (d9d1f9d8) target/nikaia-project-tests was 3.1G against a 2G limit, with one rlib entry of 1.9G and yaml-facade at 1009M.`
