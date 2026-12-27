1. **Most time:** waiting on builds. The stale binary needed a 3.5-minute build before I could even reproduce the bug. After that came the lower-std/build cycle, plus a second build to check the fixpoint. The fix itself took about 3 turns.
2. **Looked up:** nothing the issue didn't already give me. The file, both function names and the `Stmt::Return` comparison were all in the Found line. I only checked how keeps.nika walks lambda bodies (`Expr::Closure` goes through `keeps_block`), to confirm the change can't make a lambda's own `return` count differently than it already did.
3. **Checks run:**
   - Fails-before on the old binary.
   - The cycle.
   - The fixpoint compare by md5.
   - The new test with `--both-settings`.
   - `--filter keep` (108 tests).
   - Clippy on nikaia-std with the compiler feature.
   - pre-push.

   None was wasted. The second build for the fixpoint might have been skippable, but the rule asks for it.
4. **Change to builder.md:** when the issue's Found already traces the cause to a function and arm, say the builder may skip the broad probe matrix and go straight to the fix and its fails-before test. That saves reading time, not builds.
5. **What the issue lacked:**
   - `complete`: it had the probe, the expected result with its ADR (ADR-views-3 D2), the traced cause with file and arm, and the twin shape.
   - `knowledge: Lowering and lower-std | A change to keeps.nika re-lowers only keeps.rs and lowered.rs here, so the cycle takes minutes, not the ten minutes the facts warn of for keep-rule changes.`
6. Fact: Core | The project-tests cache already sits at about 1.9G against `NIKAIA_CACHE_LIMIT=2G` with under 6G of disk free, so a run that adds large cache entries can push the disk below the 3G line where the end-of-run step deletes the cache.
