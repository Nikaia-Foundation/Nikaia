1. The run was short, about 6 turns, and nothing cost much. Working out which test failed and why took the most. That was the NK1383 warning against an empty `.stderr`, read from `qa-input.txt`.
2. I looked up nothing in ADRs. I needed two things the brief could have named. One was the path of the failing test file. The other was the fix for a `len()` on text, which is `.bytes.len()`. The warning text itself gives that fix.
3. I ran only `nikaia test --both-settings --filter a_copy_per_type`, and it passed. I did not run `pre-push.nika` or `cargo fmt`, because only a `.nika` test changed. I skipped `pre-push` and did not write that under `Deviation`. Nothing I ran was wasted.
4. Have `qa-input.txt` include the one-line cause of the failure, such as "stderr expected empty, got NK1383 warnings", so I don't have to diff by hand. Also tell QA to build the report before reading the log. It already pointed at `qa-input.txt`, so the saving is small.
5. `complete`. This issue was a batch QA task with no issue body to judge. The log held the failure, the test name and the warning text.
6. Fact: Core | A new warning (NK1383 `len()` on text) turns a `tests/compiler` test with an empty `.stderr` red. Older tests that call `.len()` on text need `.bytes.len()`, which keeps the stdout.
   Fact: Core | The brief's report path `docs/briefs/lowering/qa/qa-task.md.report.md` needs `mkdir -p qa` first. Drop the `Fixes:` line when the batch's issue is already closed or is not this commit's own.
7. Fact: none
