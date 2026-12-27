1. **Most time:** waiting on `warnings.nika` for a compiler `.nika` (about 12 min a count, run twice, the second time inside pre-push). Orphaned runs from a call that exited 144 competed with it.
2. **Lookups:** whether `develop` already held the `prove_kept` fix (it did, 7539dea30f), and whether the driver merges `develop` before it re-checks (read from `drive_pull`, not confirmed at the short-check call site).
3. **Checks:** useful were warnings on `drive.nika`, the 57 driver tests and the final pre-push. Wasted were the count and pre-push with `develop`'s hunk applied, then reverted; the build and clippy mattered only for that hunk.
4. **Brief change:** the driver should put, beside each red warning, whether `origin/develop` already fixed it, or merge `develop` before handing the red to QA.
5. **Input gaps:** `rules-gap`: the QA input did not say which red lines came from lane commits and which from `develop`.
6. Traps:
   - `Fact: Core | Before fixing a red line in a lane, check git show origin/develop:FILE, because develop may already hold the fix, and copying its hunk into the lane can turn lowered_digest_names_its_set and walk-version red.`
   - `Fact: Core | warnings.nika on any crates/nikaia-compiler/src/*.nika counts the whole tree and took about 12 minutes here, so run it in the background and check ps for orphaned copies after a killed call.`
7. `Fact: none`
