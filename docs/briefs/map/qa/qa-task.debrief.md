1. The path confusion cost the most. The brief names `docs/briefs/map/qa-input.txt` and the report goes in `qa/`, so I listed the wrong directory first. After that, reading the failures was quick. The real time sink was the trial merge, which hit a conflict in `lowered.rs`.
2. I looked up nothing in ADRs or the language. I did have to find out that the fix was already on `origin/develop`. The brief could have told me to run `git fetch` and `git log HEAD..origin/develop` first.
3. Checks run: the two failing tests, the diff of the actual output against the `.stdout`, and the merge-and-retest of both tests.
   - The expensive output dumps were wasted, because I did not diff first.
   - Whether the dump was stale or a real regression only showed in the `.stdout` diff.
   - The pre-push checks and clippy were not needed because nothing was committed.
4. Change to the brief or `qa.md`: make step 1 "fetch `origin/develop` and list `HEAD..origin/develop` for the failing files". Often the red is already fixed upstream. Add that the driver has already merged the batch, so QA should not merge locally.
5. `complete`. The input held the failing output and the unpushed commits. It did not name the blamed commit (519184fc), but that is no rule's job.
6. Facts:
   - Fact: Core | A QA run whose red tests were fixed upstream commits nothing; check `git log HEAD..origin/develop -- <failing files>` before diagnosing.
   - Fact: Core | A trial `git merge origin/develop` conflicts in the generated `lowered.rs`; `git merge --abort` it, since `lower-std` regenerates that file.
   - Fact: Scripts | `nikaia test` output for a failing program prints the whole actual stdout; diff it with `sed -n '/^FIRST_LINE/,$p' out | diff - tests/X.stdout` instead of reading it.
7. Fact: none
