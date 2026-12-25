**(1) Cost:** Very little. Most went into telling whether the red was still live: reading `check.log`, the driver log and the `drive.nika` check code.

**(2) Looked up:** that `check-result.txt` can predate HEAD, and where the check for the mark writes its verdict (`drive_check_suite` in `scripts/drive.nika`). The input didn't say that HEAD already held the red commit and was green.

**(3) Checks:** I ran no build or test. I used `git log`, the ancestor check, a `fetch`, `status` and the driver log. None was wasted, but the green verdict for `0aa3ded9` comes from the driver log, not from a run of mine.

**(4) One change:** before starting QA, the driver should drop a red whose commit is already an ancestor of a HEAD with green short checks. Failing that, `qa-task.md` should say to test this first.

**(5) Issue:**
- `rules-gap`: the input did not give the time of the red verdict, the current HEAD or that HEAD's check state.
- `knowledge: Scripts | A red in check-result.txt may be older than HEAD, so compare its commit with HEAD (git merge-base --is-ancestor) and read drive.log for a later green before reading check.log.`

**(6)**
Fact: Scripts | The warnings at the top of a red `merge-develop` check.log are not the failure; the `MERGE re-lowering ... failed` and `ESCALATE` lines at its end are.

**(7)**
Fact: none
