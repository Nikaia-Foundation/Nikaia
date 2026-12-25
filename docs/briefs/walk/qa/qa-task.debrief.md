1. **Cost:** working out why the check's merge failed while the driver's own merge of the same `develop` succeeded. `check.log` also held older `MERGE`/`ESCALATE` lines, which confused the reading.
2. **Lookups:** that `drive_check_suite` passes its own binary as LOWER while "their emitter" builds into `target/ledger-target`, and that the lane had already merged `develop` (fa0439af35) after the check started.
3. **Checks:** `drive_relower` with and without the fix, all 51 `drive_` tests and `pre-push` were useful. My first without-fix run was wasted because I filtered its output wrongly. I did not rerun the real merge check, so only the stubbed case proves the fix.
4. **One change:** have `qa-input.txt` state the checked commit, the lane's current HEAD and whether HEAD already contains that `develop`.
5. **Issue:** `knowledge: Scripts | a check's merge (drive_check_suite) passes different BUILD and LOWER strings from a pull's merge (drive_merge_build, drive_merge_lower), so test both when changing drive_merge_regenerate.`
   **Left out of my report:** from reading only, a bounds-expectation conflict in a check's merge should abort at `build != drive_merge_build()`. I did not run it, so treat it as suspected.
6. `Fact: Scripts | NK1171 in a merge's lower-std for a method that develop's std has means the lowering binary predates that method, not that the source is wrong.`
   `Fact: Scripts | a drive test's failure output is a diff with "-" and "+" lines, so read its tail rather than filtering from a case header.`
7. `Fact: none`
