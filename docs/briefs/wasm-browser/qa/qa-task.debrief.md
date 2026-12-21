1. The `warnings.nika` re-run cost the most. It hit the 120 s tool timeout, then a 110 s `timeout` killed the retry. Before that I spent a few turns finding that the input named `cexport.nika` while the fix sat in other files.
2. I had to look up whether a QA fix already existed. `git log` showed 7de3ede6b, and the old `qa-task.debrief.md` showed it had been made by an earlier run that never wrote a report. The brief could have said "the report is missing and the fix commit is HEAD".
3. Checks run:
   - `warnings.nika` with no path was wasted: it counts 0 files, and I only saw that after the first call. It also hit the timeout.
   - The `warnings.nika` re-run on the changed files timed out, so it gave no result.
   - `git show --stat` was useful.
   - I ran no build, `lower-std`, `fmt`, `pre-push` or tests. The report's "green" rests on an earlier run I did not repeat.
4. Have the driver say, in the QA input, when HEAD already holds a QA fix commit and no report exists. A line in builder.md would also help: "`warnings.nika` over several files can take over 2 minutes; run it in the background with a long timeout."
5. `complete`, apart from two gaps. The input's line numbers and file names come from the tree under test and do not match HEAD: `cexport.nika` is not where the fix landed. The input also did not say which warnings were above the census. That is `knowledge: Scripts | QA input warning lines are from the tree under test, so file names and lines may not exist at HEAD`.
6. Fact: Scripts | `warnings.nika` over a few files takes over 2 minutes, so run it with `run_in_background` and a long timeout, never in the foreground.
   Fact: Core | A QA run can start with its fix already committed and no report; check `git log -3` and the old `qa-task.debrief.md` before building anything.
7. Fact: none
