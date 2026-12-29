Result: done
Tests: `target/fast/nikaia test --std` gave 376 passed, 0 failed (before the fix: 374 passed, 2 failed); pre-push expectations were green with 1470 tests
Gate: green
Deviation: the commit subject says `(#6137)` and the other short-check steps were not rerun, since the driver runs them again
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: `suite.log` and `check.log` keep only the last 200 lines, which dropped the names of the two failing std tests, so the whole `nikaia test --std` had to be rerun to find them
Fact: Core | `nikaia test --std` runs the `test` blocks as compiled into the binary, so after editing one, run `lower-std` and then rebuild before rerunning it (2026-12-29, 42a13e75).
