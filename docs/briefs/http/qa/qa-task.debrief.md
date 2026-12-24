1. **Cost:** reading the cache pruner and the callers' limits to explain why one test's rlib vanished, since the test passes on its own.
2. **Looked up:** `prune` and `recently_used` in `crates/orchestrator/src/cache.rs`, the 4G note at the top of `scripts/gate.nika`, and the `it` call in `scripts/drive.nika`.
3. **Checks:** the single test, three `drive_*` tests, `check`, warnings and pre-push were useful; none was wasted. I did not rerun the full `it` suite, so the eviction was never reproduced.
4. **One change:** `qa-input.txt` should give each step's environment (`NIKAIA_CACHE_LIMIT`) and the cache's entry sizes.
5. - `rules-gap`: the input did not say that the driver's `it` run inherited a 2G limit while `gate.nika`'s full runs use 4G.
   - `knowledge: CI and caches | On unix the pruner protects only locked entries, so a recently used entry can be evicted between two builds of one test.`
6. - `Fact: Core | An it test that finds a cached file gone (None, not rewritten) points to cache eviction under NIKAIA_CACHE_LIMIT, so check the entry sizes before suspecting the batch.`
7. - `Fact: CI and caches | The std entry target/nikaia-project-tests/rlib/<key> was 1.9 GiB against the 2G limit (e618f626e5, 2026-12-24).`
   - `Fact: CI and caches | proofs/ held 2.2 GiB in unstamped files that the pruner's entry count leaves out (e618f626e5, 2026-12-24).`
   - `Fact: CI and caches | scripts/drive.nika now gives its short-check it run NIKAIA_CACHE_LIMIT=4G (c94c879f, 2026-12-24).`
