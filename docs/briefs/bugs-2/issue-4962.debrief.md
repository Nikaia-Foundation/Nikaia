1. **Cost:** the 17-program `drive_*` run with `--both-settings` took the most time (5m17s). Reading the merge paths of `scripts/drive.nika` took the most turns.
2. **Looked up:** every place that judges a conflict: `drive_merge_try`, `drive_queue_merge_try`, and the previews `drive_merge_sources`, `drive_merge_how` and `drive_only_merges`. Also the test seams `--merge-fetched`, `--take-shared` and `--queue-merge-using`.
3. **Checks:** `nikaia check`, fmt, the new test (it fails on the unfixed script), 16 other `drive_*` programs, and pre-push three times. One full pre-push and one `--only warnings` run were avoidable: both came from a stray `.clone()` (NK1350) in my test, and my first grep hid the red line. The first test draft was also refused, for `\{` in an f-string and a moved `lower`. No compiler build was needed.
4. **One change:** `builder.md` should say to run `pre-push.nika -- --only warnings` on a new test before the long test run.
5. **Issue lacked:**
   - `rules-gap`: it named the two merges but not the previews that ask git first. With only the merges changed, a lane's merge before its next issue and the check for the mark would still have reported a conflict.
   - `knowledge: Scripts | A conflict rule in drive.nika must also go into drive_merge_sources, drive_merge_how and drive_only_merges, which judge a merge without making it.`
6. **Traps:**
   - Fact: Scripts | A change to how `scripts/drive.nika` resolves a merge conflict must also go into its previews `drive_merge_sources`, `drive_merge_how` and `drive_only_merges`, or lanes still skip the merge.
   - Fact: Scripts | `scripts/drive.nika` is not fmt-clean at HEAD, so run `nikaia fmt` on a scratch copy and compare only your own functions.
   - Fact: Core | `pre-push.nika` prints a new warning as an indented `NK1350: 1, the census says 0` line, so check its exit code and do not filter out indented lines.
7. **Same work area:**
   - Fact: Scripts | Driver merges are tested in temp repositories with stub commands: `--merge-fetched LOWER BUILD BADGES`, `--take-shared DIR STATE LOWER BUILD BADGES`, `--queue-merge-using LOWER BUILD BADGES DIR LANE...`; `tests/compiler/tests/drive_walk_version.nika` uses all three.
   - Fact: Scripts | The 17 `drive_*` programs on merge, queue, check, pull, pin and wake took 5m17s with `--both-settings` (2026-12-24, the change of b6f393be).
