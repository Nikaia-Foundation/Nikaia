1. **Most cost:** two test runs that failed for reasons of my own.
   - I passed `repo` on after it had been moved (NK2105).
   - `args[5]` needed a clone (NK1131). It showed only as `NotFound("proved.log")`, because the child `nikaia run scripts/drive.nika` failed silently inside the test.
   - Each one cost a `check` run to find. Finding out that step 1 had already landed cost one `git log` and nothing more.
2. **Looked up:** nothing in the ADRs. I grepped to check that `process::Output` is the type of `process::run`'s result, and read the `--proved-lines` dispatch and `drive_tail` in `drive.nika`.
3. **Checks run:** `drive_proved` test (3×), `check scripts/drive.nika` (2×), one hand run of `--proved-summed`, `pre-push`, the commit dry run.
   - Wasted: the first blessed test run. Running `check scripts/drive.nika` before any test would have caught the clone error.
   - No build or `lower-std`, since only scripts changed.
4. **Saving change:** the brief generator should check the issue's *Cause* line against HEAD (grep the traced line, here `2>&1`) and say "already changed by <commit>". I would have planned only the test from the start.
5. **What the issue lacked:**
   - `wrong I7`: the traced `2>&1` was already gone on develop, removed by "The driver reads proved.nika's figures from stdout alone", before the issue was filed or rewritten.
   - `knowledge: Scripts` | a test program that runs `nikaia run scripts/X.nika` shows a compile error in X only as an empty child stdout, so run `nikaia check scripts/X.nika` first.
6. Fact: Scripts | A test that drives `scripts/drive.nika` through `process::run` hides drive's compile errors (only a later missing file shows), so `nikaia check scripts/drive.nika` after each edit, before the test.
   Fact: Scripts | A `process::run` argument built as `f"./{arg}"` from `cli::args` gives no NK1308 warning and needs no `.clone()`, unlike a bare `args[i]` (NK1131).
7. Fact: none
