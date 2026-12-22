1. **Cost:** very little. The run was a handful of calls; the pre-push check and the cargo test build took most of the time.
2. **Look-ups:** only the failing test's source (`crates/nikaia/tests/it/range_spelling.rs`) and the added `.nika` line. The brief could not reasonably have held more.
3. **Checks:** `range_spelling::`, the one program test with `--both-settings`, and `pre-push.nika` were all needed. The `cargo build` did nothing (0.08s), though the commit times had suggested a stale binary.
4. **One change:** have the builder cheap checks run `cargo test --test it -- range_spelling::` whenever a commit adds or changes a `.nika` file. It takes under a second and would have caught this before QA.
5. **Issue:** complete.
6. Fact: Core | A new `.nika` file, test programs included, writes exclusive ranges as `0..<n`: `range_spelling::` refuses any `for` head with a bare `..`, and no program test or `pre-push` run shows it.
7. Fact: none
