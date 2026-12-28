1. **Cost:** the real gate runs under callgrind, about 6 minutes for the longest batch. I repeated part of it because my `setsid` without `-w` detached, so two gates shared `target/perfgate` (one read +99 %). Finding the cause itself took few turns once I read `strace` and `cache.nika`.
2. **Looked up:** `cache_settle` and `prune` (`crates/nikaia/src/cache.nika`, `crates/orchestrator/src/cache.rs`), `walks_read` in `bounds.rs`, the driver's perf step in `drive.nika`, and that `bare_env` was only on the bugs-2 lane.
3. **Checks:** `perfgate_baseline` on the old and new gate, `perfgate_trust`, pre-push, the old and new gate on a filled cache, and the driver's command in its environment against a run by hand. Wasted: the collided pair and the driver/hand pair after it. My `NIKAIA_CACHE_LIMIT=1M` run pruned the cache, so it showed the walk only in check.gate.
4. **One change:** have the driver keep a red gate's `target/perfgate/out/*.callgrind`. Comparing them per function would have named `cache_settle`, or shown another cause, for the original run, which stays unproved.
5. **Issue:**
   - `wrong I7`: the empty `XDG_CACHE_HOME` run was listed as ruling the cache out, but an empty cache has nothing to walk.
   - `broke I5`: 21809c23d is not in this clone, and the driver's callgrind files were gone.
   - `knowledge: Measuring | A process that adds a user-cache entry may walk the whole cache as it ends (cache_settle), and a rerun that finds the entry does not.`
6. **Traps:**
   - `Fact: Measuring | Count a nikaia command by hand with NIKAIA_CACHE_DIR set to a new empty directory, or the first run may include a walk of the whole user cache.`
   - `Fact: Measuring | Never run two perfgate runs at once: they share target/perfgate, and one sums the other's callgrind file into its row.`
   - `Fact: Scripts | setsid forks and returns at once when it is a process group leader; use setsid -w to wait for the command.`
7. **Same work area:**
   - `Fact: Measuring | Key files of the perf gate: scripts/perfgate.nika, benches/perf.baseline, tests/compiler/tests/perfgate_baseline.nika, and drive_watch_tests in scripts/drive.nika.`
   - `Fact: Measuring | Gate by hand: nikaia run scripts/perfgate.nika -- --only check.gate,check.chain; 1028344036 and 506021143 on callgrind-x86_64, 2026-12-22, compiler 3098605994 with the change of 56dfcc22.`
   - `Fact: Measuring | A walk of a user cache of 34,809 paths cost +34.8 M instructions in check.chain and +34.5 M in check.gate, 2026-12-22, 3098605994.`
   - `Fact: Measuring | getenv cost 5.2 M of check.chain's 505 M instructions with about 200 environment variables, 2026-12-22, 3098605994, so the environment's size moves the count.`
