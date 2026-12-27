1. **Most cost:** almost nothing. The probe passed on its first run, and `git log --grep='Instant'` turned up the fixing commit (52d34a28e, the fix for #3640) in one call. The only open question was whether a test was still needed, since #3640 had already added one.
2. **Looked up:** where `std.contracts` lives. My grep used `crates/nikaia-std/src/std.contracts`, but the file is at `crates/nikaia-std/std.contracts` (I saw that path in the fix's commit stat). I also searched `target/bins/` for a binary from before the fix, and there is none.
3. **Checks run:** the probe, the new test in both settings on `$NIKAIA_OLD`, pre-push with the test staged, and the commit dry-run. The pre-fix binary search was wasted: no saved binary predates the fix.
4. **One change:** the driver could run the issue's probe on HEAD before it starts a builder. If the probe already passes, the brief can say so and name the fix's commit, which leaves only the pinning test to write.
5. **What the issue lacked:**
   - `rules-gap`: no rule makes the driver re-check whether a sibling issue fixed an open one. #3640 and #3643 describe the same defect, and the commit closing #3640 did not mention #3643.
   - Otherwise `complete`: the supervisor's comment gave the exact pinning test.
6. Fact: Core | `std.contracts` is `crates/nikaia-std/std.contracts`, not under `src/`.
   Fact: Core | `target/bins/` keeps only recent HEADs, so for an issue fixed before them a fails-before run is impossible: say so under `Tests:`.
7. Fact: none
