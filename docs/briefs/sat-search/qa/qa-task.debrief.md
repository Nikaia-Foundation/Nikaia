1. **Biggest cost:** chasing why `target/check-tree` had a stale `nikaia_compiler` library (timestamps, hashes, `drive.nika`'s check flow). I never found the cause; confirming the red didn't reproduce took only a few calls.
2. **Lookups:** where the mark's check runs (`target/check-tree`, its own `target/`), the order of the checks in `drive.log`, and cargo's `fast/build/<pkg>/<hash>/` layout.
3. **Checks:** `cargo build` in the main checkout and in check-tree. Both were no-ops, so the real evidence is the 18:34–18:42 rebuild timestamps. I did not run clippy, tests or `pre-push`, since no file changed.
4. **Most useful change:** have the driver retry a red `cargo build` once in check-tree before starting QA, and put that result, the check's time and the worktree path in `qa-input.txt`.
5. **What the input lacked:**
   - `rules-gap`: it did not say the red was about four hours old, or that check-tree had been rebuilt since.
   - `rules-gap`: it did not say the build ran in `target/check-tree`; my first build was in the main checkout.
6. **Traps:**
   - `Fact: Core | A red check for the mark is built in target/check-tree with its own target/, so reproduce it there, after comparing check.log's time with the artefacts under target/check-tree/target/fast/build.`
   - `Fact: Core | A check-tree build where nikaia lacks items of nikaia_compiler that the lowered files do hold is a stale library, not a source defect (seen at c06eda3b, 2026-12-25).`
7. **Work area:**
   - `Fact: CI and caches | scripts/drive.nika's drive_check_suite and drive_check_run run the mark's check; its log is <lane>/check.log and its verdict <lane>/check-result.txt (2026-12-25, c06eda3b).`
   - `Fact: CI and caches | In target/check-tree a rebuild of nikaia-compiler through the linked nikaia took about 8 minutes, 18:34 to 18:42 (2026-12-25, c06eda3b).`
