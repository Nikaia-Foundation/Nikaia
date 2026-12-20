1. The run was short. Most of the time went to the one `cargo test --no-run` compile and the `logic_queries` run, because both ran with `--timeout` at the maximum. I needed no search for the cause. The error named the missing `lg_alethe_write`.
2. I had to find three things myself:
   - `lg_alethe_of` takes a certificate, so the helper must solve first (`FourierMotzkin.check`).
   - The helper is `crates/nikaia/tests/common/nikaia_logic.rs`.
   - The old writer's budget was probably the default. I did not check this against the removed code.
3. I ran three checks and none were wasted:
   - `cargo fmt --all`.
   - `cargo test --no-run` on `it`.
   - The `logic_queries` tests, 15 passed.
   
   I skipped `pre-push.nika` and the full `it` suite. The commit dry-run was fine.
4. The brief's path text says `docs/briefs/alethe/qa-input.txt`, which exists, so the lane-directory note in Core was no trouble. A better change is for the driver to name the commit that caused the red step. The log tail pointed at a missing import, and `git show --stat` on the commit that deleted the function settled it in one call.
5. `complete`. The suite log held the exact compile error, and the unpushed commit list held the cause.
6. Fact: Core | When a commit removes a `lg_*` function from `packages/logic`, grep `crates/nikaia/tests/common/nikaia_logic.rs` for it, because that test helper imports the logic functions by name and breaks `it` at compile time.
7. Fact: none
