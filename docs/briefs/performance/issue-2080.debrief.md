1. **Most cost:** getting a faithful "new compiler, warm store" state. `NIKAIA_NO_CACHE` gave a false 34 s, the cache-dir copy changed the store key, and only a copy of `packages/logic` without its `target/` worked. Callgrind of logic's check also ran for about 50 minutes, for the step 3 split.
2. **Looked up:** where the lowering cache lives (each package's own `target/nikaia/cache`, not `NIKAIA_CACHE_DIR`), what `compiler_identity` hashes, and the commit for #2395 that had already fixed the issue. A `git log` on the issue's file since the issue's HEAD would have handed me that commit in one line.
3. **Checks:** the store test (useful), slot and direct builds, a `/proc` replay of the wrapper (it confirmed the 28 s but became moot) and callgrind. Wasted: the `NO_CACHE` runs, the `fresh.sh` cache-copy runs, and three `NIKAIA_LOWER_TIMES` attempts that printed nothing.
4. **Change:** for a performance issue, builder.md should say to re-measure the issue's probe on HEAD first and run `git log <issue HEAD>..HEAD -- <named files>`, before building anything. That alone would have settled Done-when in about 5 turns.
5. **The issue:**
   - `wrong I7`: the suspected re-emission was false. The cost was the ledger being inferred again on a cache hit.
   - `broke I5`: the "37 s front end" also counted building `scripts/solver.nika` itself.
   - `rules-gap`: an issue measured at an old HEAD gives no "measured at" warning for fixes that land later.
   - `knowledge: Measuring | a package's lowering cache lives in its own target/nikaia/cache, so a cold-compiler simulation removes that directory (on a copy), not NIKAIA_CACHE_DIR`.
6. **Traps:**
   - `Fact: Measuring | NIKAIA_LOWER_TIMES prints only for lower-std; a program build, nikaia lower and the wrapper print nothing, so split their time with callgrind or nikaia check vs nikaia lower.`
   - `Fact: Measuring | NIKAIA_NO_CACHE does not stand in for a new compiler: it also disables the wrapper's lowering-cache hit and adds about 30 s that no real build pays.`
   - `Fact: Probes | the rustc store key holds every --extern path, so copying NIKAIA_CACHE_DIR elsewhere misses the store; a program's crate name carries its directory's tag, so a new slot directory misses it too.`
