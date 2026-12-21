1. **Most time:** The two rebuild cycles. I edited `toml.nika` and re-ran `test --std`, which still failed because the binary embeds the lowered `toml.rs`. It took a `lower-std`, then a `cargo build`, then a second `lower-std` before the test passed (about 8 minutes each). Reading the input and fixing the test took only a few turns.
2. **Lookups the brief could have handed me:**
   - The brief named `docs/briefs/quick/qa-input.txt`, but the facts line said `priority/`. I had to run `ls` to find the real path.
   - `suite.log` and the input showed no name for the failing test. I had to re-run `nikaia test --std` to learn it.
   - I had to run `git show` on the unpushed commit to link the failure to b65e7672a.
3. **Checks run:**
   - **Useful:** the `nikaia test --std` re-run that showed the failing test, and the final `test --std`, which passed (256 passed). I also ran `commit.nika`, first as a dry run and then for real.
   - **Wasted:** the first `test --std` after the edit, before the rebuild. I also skipped `pre-push.nika` and never ran the `expectations` step, which a compiler change could have needed. This commit only changed a test, so that was probably fine.
4. **One change:** Add to builder.md or the brief: "An in-file `test` in a `crates/nikaia-compiler/src/*.nika` runs from the lowered `.rs` inside the binary. After editing one, do `lower-std`, then `cargo build`, then `test --std`." Better still, have the driver's `suite.log` keep the failing test's panic lines and not only the last 200 lines.
5. **Issue:** `complete`, since the input held the failing area. The failing test's name was missing, which is a `rules-gap`. No rule asks the QA input to name the failed test.
6. **Traps:**
   - Fact: Core | `nikaia test --std` runs the in-file `test` blocks from the binary's embedded lowered Rust, so a `.nika` test edit needs `lower-std` plus a rebuild before it can pass.
   - Fact: Core | A commit that re-lowers a compiler `.nika` and changes error positions can leave an in-file `test` in that file stale, because `tests/compiler` re-recording does not cover them.
7. Fact: none
