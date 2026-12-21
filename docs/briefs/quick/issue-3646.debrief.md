1. **Most cost:** working out why a report outside the repository is refused. The script opens it with `fs::Root::Dir(".")`, and I had to read ADR-raw-sinks-1 D2, D11, D12 and D14 to find a root that is allowed: one taken from the environment (`$TMPDIR`). After that, the build and tests took about 15 turns.
2. **Looked up:**
   - ADR-raw-sinks-1 D11: a `Dir` root that comes from the environment is not counted as outside data.
   - Under `nikaia test`, `fs::scratch()` is made inside the test's own directory, not under `/tmp`. So the test has to pass `TMPDIR` through `process::run(...; env:)`.
   - The `catch { error.message() }` form.
3. **Checks run:** `check`, the new test (blessed, then both settings), the 13 `commit_*` tests, `drive_scripts_only`, a fails-before run of HEAD's script on a scratch repo, and pre-push twice. The first pre-push run was partly wasted: it was red on an NK1350 `.clone()` warning in my test, which running `check` on the test first would have caught.
4. **Brief change:** for script issues, add "run `nikaia check` on the new test file too; pre-push's `warnings` step counts tests".
5. **Issue:** `knowledge: Scripts | commit.nika reads the report under fs::Root::Dir("."), so the refusal is the run-time check of ADR-108 D3, and an operator-chosen root ($TMPDIR, ADR-raw-sinks-1 D11) is the allowed way out`.
6. Fact: Scripts | `scripts/*.nika` such as `commit.nika` are still in 4-space indent and `nikaia fmt --check` lists them. Reformatting one is a separate commit, so leave its indent alone in a change.
   Fact: Scripts | Under `nikaia test`, `fs::scratch()` is made inside the test directory, not `$TMPDIR`. A test of temp-directory behaviour sets `TMPDIR` through `process::run(...; env: [("TMPDIR", dir)])`.
   Fact: Scripts | `commit.nika` reads a report below `$TMPDIR` (the session scratchpad) as well as below the working directory, and writes one `Fixes`/`Part of` line for each report line (#3646, c12a7d6b).
7. Fact: none
