1. **Most cost:** the two waits, a cold `lower-std` plus build of about 15 minutes and the tests of about 10. Reapplying the branch's patches also took several turns: `git apply --reject` failed on `bigint.nika` and `std.contracts`. It went faster once I took the branch's whole file (or its contracts section) and laid develop's small changes on top.
2. **Looked up:** how the earlier run measured, in `issue-2824.debrief.md`. Its recipe was right, but I could not find it under docs/measuring.md. Also that a sysroot copy needs the root `Cargo.toml` with the `members` list cut down to the crates the archive holds.
3. **Checks:** the step 1 test on `$NIKAIA_OLD`, the cycle, the bigint programs, `contracts::`, `packages/logic`, pre-push, and the before/after measurements. Wasted: one `nikaia fmt` comparison, since std's `bigint.nika` is not in fmt style, and a wait loop that matched its own command line and never ended.
4. **One change:** a rebuild brief should give the saved commits by hash and say "take the branch's file and lay develop's changes on top" rather than "cherry-pick". The two `.rej` rounds would not have happened.
5. **Issue:**
   - `rules-gap`: the comment names the branch but not the three commits on it (test, representation, ledger). Finding them needed `git log a42aa1c98`.
   - `knowledge: Measuring | a before/after of a std .nika change builds the "before" program with NIKAIA_SYSROOT set to a git archive of HEAD's crates/ plus the root Cargo.toml and Cargo.lock, its members cut to the crates present.`
6. **Traps:**
   - `Fact: Core | a wait loop that runs pgrep -f "PATTERN" inside bash -c finds its own command line and never ends; wait with tail --pid on the process instead.`
   - `Fact: Core | crates/nikaia-std/src/*.nika (std, not compiler/) are not in nikaia fmt's style, so do not fmt them; fmt would rewrite the whole file.`
7. **Measuring:**
   - `Fact: Measuring | perf_bigint_spigot Ir 23,989,180 -> 15,557,081, allocs 18,083 -> 12,740 (2026-12-05, commit b2e6b35a2, opt-level 3, io-method blocking).`
   - `Fact: Measuring | logic an_lra_pivot_past_i64_resumes_in_bigint Ir 15,986,184 -> 12,979,893, allocs 35,208 -> 25,898 (2026-12-05, commit b2e6b35a2).`
