1. **Cost:** the first `lower-std` with `$NIKAIA_OLD`. It re-proved for most of the roughly 20-minute cycle; the build and second `lower-std` were short. Next was undoing `nikaia fmt`, which rewrote about 300 lines that weren't mine (#4100).
2. **Looked up:** ADR-351 D1-D4 and ADR-280 D2/D3, how `params_as_places` in `throws.nika` skips methods, and whether the method panic was already filed (it is, #3835).
3. **Checks:** 15 or so probe shapes on the old binary, the cycle plus its fixpoint, `test --known`, clippy, six `--filter` runs and pre-push. Wasted: one clippy run cut off by `head`, one filter round refused for `--skip`, and a `cargo test --lib emit` in `nikaia-compiler` that matched 0 tests. I didn't run the `nikaia` crate's unit tests.
4. **One change:** `builder.md` should say to run `nikaia fmt` on a scratch copy of a compiler `.nika` and take over only your own hunks. It should also drop `--skip` from the `nikaia test` line.
5. **Issue:** `complete`. Its traced cause was right, and `box_into_channel` was the right model for the fix. A pointer to #3835 as the neighbouring method defect would have saved a few turns: `rules-gap`.
6. **Traps:**
   - `Fact: Core | nikaia test has no --skip (it is cargo test's); use --filter TEXT alone.`
   - `Fact: Core | nikaia fmt on emit_core_flow.nika or emit_sums.nika rewrites about 300 old-shape lines (#4100), so format a scratch copy and take over only your own hunks.`
   - `Fact: Probes | Repeated calls of one function in a scratch probe can draw NK2402 from the nikaia.contracts an earlier probe left in that directory; give each probe its own directory.` I suspect this cause but didn't check it.
7. **Same work area:**
   - `Fact: Failure channels | A function value always fails in a Box; box_opening in emit_sums.nika writes the closure that opens it into a sum, used by a call's ? (box_into_channel) and by throw error (emit_core_throw in emit_core_flow.nika).`
   - `Fact: Failure channels | Until #3835 is fixed, a method's fn parameter adds nothing to the method's error set, so its failure can panic at run time ("a function value failed outside its set"); probe with free functions (2026-12-22, 4624297c1).`
   - `Fact: Failure channels | Measure with nikaia test --filter catch (72 tests), box (30), function_value (7) and code_parameter (9), all green 2026-12-22 at 45c67472.`
