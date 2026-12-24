1. **What cost the most.** About 90 minutes of wall time went to callgrind runs of `nikaia build` that waited forever in io_uring's `submit_and_wait`. They needed `NIKAIA_RUNTIME_CONFIG` with `io-method = "blocking"`, and I only found that out from a `callgrind_control -b` backtrace. Next most: finding a command that triggers settle at all (`check` never does), and a fails-before binary, because `$NIKAIA_OLD` already held my uncommitted change.
2. **What I looked up.**
   - The Nikaia forms for sync file I/O: `fs::write` and `read_to_string` can pause, while `fs::open`, `File::read`/`line` and `rename` are sync.
   - Top-level constants are `comptime NAME: T`, not `const`.
   - The Rust that `crates/nikaia` calls is listed in `crates/nikaia/contracts/crate.contracts`.
   - A crate-level clippy allow list exists for lowered files.
   
   The brief could have handed me all four.
3. **Checks.**
   - Useful: the lower-std/build cycle, the new test, `cache_prune_counts`, orchestrator `cache::` unit tests, it `cache::`, clippy, pre-push.
   - Wasted: two hung callgrind builds, the `nikaia run` measurement (the program execs, so callgrind lost it), and `--toggle-collect` allocator counts (call counts are not limited to the toggled function).
4. **One change.** In builder.md's measuring line, say that any callgrind of a `nikaia` subcommand that builds (`build`/`run`/`test`) needs the io-blocking runtime config and `timeout -s KILL`.
5. **What the issue lacked.**
   - `wrong I7`: "walks the whole shared cache after each compile" is false. `check` never prunes; only a process that added an entry does, and 240k calls was not reproduced (23.5k on target/nikaia-project-tests, 64k on ~/.cache).
   - `broke I5`: no command was given that actually reaches `prune`.
   - `knowledge: Measuring | settle runs only in a process that called use_entry on a new entry; a seeded fresh-cache build is the cheap trigger.`
6. **Traps.**
   - `Fact: Measuring | A `nikaia build` under valgrind hangs in io_uring (comptime_bundle_toolchain) unless NIKAIA_RUNTIME_CONFIG names a file with io-method = "blocking".`
   - `Fact: Core | $NIKAIA_OLD can be built from the working tree, including your uncommitted change, so take a fails-before binary from an older target/bins/<sha> instead.`
   - `Fact: Core | A crate.contracts signature `(text: String)` lowers to an owned String, so a Rust fn taking &str needs `ref String`.`
7. **For the next builder in this area (CI and caches).**
   - `Fact: CI and caches | The user cache settle is cache_settle in crates/nikaia/src/cache.nika; its record is .nikaia-size `<bytes> <settles>`, and the walk runs when the record is missing, when record plus added passes the limit, or every 32nd settle (79eb0720).`
   - `Fact: CI and caches | To measure, run callgrind on `nikaia build` of a fresh package with NIKAIA_CACHE_DIR set to a `cp -al` copy of target/nikaia-project-tests minus rlib/, NIKAIA_CACHE_SEED set to the original, and io-blocking config.`
   - `Fact: CI and caches | 2026-12-21, 79eb0720 vs 11be34584, 981 MiB cache: prune 8,953,381 Ir (2.08%) before; after, no prune and cache_settle 2,404,772 Ir (0.57%), 99.4% of it size_of of the added entry.`
