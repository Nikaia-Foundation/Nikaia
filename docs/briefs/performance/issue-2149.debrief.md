1. **Most cost:** checking whether the in-memory key could serve as a disk key. I had to trace `Parsed`'s `Debug` down to `InternerContext`, then lasso's `ThreadedRodeo`, then winnow-grammar's `Hasher = ahash::RandomState`. That took about 8 turns. Close behind: finding that a `sync` function cannot do file I/O (NK2202), which forced a new non-`sync` entry point.
2. **Looked up:** that `comptime_computed` is `sync`, so the issue's "read with `std::fs` in `comptime_computed`" cannot be done as written. Also how the pieces work: `use_entry` (entries sit two levels below the cache root), that `bundle()` is lazily held in `BuildTimeDir`, the `Symbol` debug format and `from_index`, and that dependency files are already in `ComputeHost.files`.
3. **Checks run:** lower-std twice (fixpoint), build, callgrind on the probe twice, the two new tests under `--both-settings` and on the old binary, a 28-test `comptime|build_time|claim` filter, 114 `it` tests, `--lib` unit tests, clippy, fmt, pre-push. Wasted: the `--lib comptime_run::` and `grammar_run::` runs, which matched 0 tests. Also a `sleep`/`tail` poll before I waited properly.
4. **Biggest saving:** a line in the issue's *Files and limits* saying "`comptime_computed` is `sync`: the disk I/O needs a non-`sync` wrapper called from Rust through `block_on`". That would have settled the shape before any reading.
5. **What the issue lacked:**
   - `wrong I7`: it says the in-memory key can be handed over as the disk key, but its files hash prints an interner whose map order is random per process.
   - `rules-gap`: the host signature it gave (only `value_key`) left out `user_cache_dir`, `use_entry` and `unique_beside`, which the lookup needs.
   - `broke I5`: the test's own `NIKAIA_CACHE_DIR` costs a cold bundle build, and the issue does not weigh that.
   - `knowledge: Core | a sync tools function cannot read files either (NK2202 on fs::read_to_string), not only write them`.
6. **Traps for the next builder:**
   - `Fact: Core | printed_hash/Debug of a Parsed is not stable across processes (the interner's lasso map uses ahash RandomState); key a disk cache on names resolved through parsed.text, not Symbol numbers.`
   - `Fact: Lowering | a `const` item in a compiler .nika is refused by the parser ("Didn't expect `const`"); write `comptime NAME: T = …`.`
