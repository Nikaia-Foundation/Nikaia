Result: partial, the build and the right fold in the test hold through "A fold over a rule that takes a type folds that type's copy of the rule (Fixes #5940)", but no commit says `Fixes #2499`; what is left is closing #2499 by hand, no code
Tests: `a_par_fold_over_a_frame_that_takes_a_type` with `--both-settings` 1 passed, 0 failed; `a_grammar_fold_over_a_rule_that_takes_a_type` without `--both-settings` 1 passed, 0 failed; own probe with `par_fold(LINE[i64], …)` printed 42 for three lines and 12345000000 for a million lines, the same as the serial `fold`; no fails-before run
Gate: none, pre-push, fmt and clippy were not run because I changed and committed nothing
Deviation: built and committed nothing, because the defect was already gone on `HEAD` and the builder rules say to stop then
Found: none
Needs: supervisor decision, close #2499 as done by #5940?
Changelog: none from this run; the change came with #5940
Issue: its text and comment were out of date, since #5940 had already built the same work and its test; I did not look up the matching rule number in docs/issues.md
Owner: none
Comment: #1019, the part of step 8 split off as #2499 (`par_fold` over a generic `@frame` rule) is on `HEAD` through the commit that fixes #5940
Friction: little; one probe call was lost because `scripts/probe.nika` refuses a `--file` path outside the working directory
Pushed: none

> I built and committed nothing: the defect in "`par_fold` over a `@frame` rule that takes a type parameter" (#2499) is already fixed on `HEAD`. The fix is the commit "A fold over a rule that takes a type folds that type's copy of the rule (Fixes #5940)". #2499 can be closed as done by #5940. That commit doesn't name #2499, so the issue won't close by itself.
> 
> **What works now**
> - **Syntax:** the parser accepts type arguments on the rule in `par_fold(LINE[T](2), …)` and `fold(Item[T], …)`. This covers the refusal in the 2026-12-22 comment, and its open question about `fold`.
> - **One copy per type:** the compiler makes one copy of the rule for each type it is used with.
> 
> **How I checked it** (the `target/fast/nikaia` binary has all compiler commits on `HEAD`)
> - **The test the issue asks for exists:** `tests/compiler/tests/a_par_fold_over_a_frame_that_takes_a_type.nika` folds a generic `@frame(boundary: "\n")` rule at `i64` and at `bool`, and its `.stdout` holds 6 and 40. It passes with `--both-settings`.
> - **The plain `fold` test passes too:** `a_grammar_fold_over_a_rule_that_takes_a_type`, run without `--both-settings`.
> - **My own probe in the issue's shape:** `entry rule total -> Sum = par_fold(LINE[i64], Sum, …)` over `rule LINE[T] -> T = n:dec[T](digit+) frame_end -> { n }`. Three short lines gave 42. One million lines gave 12345000000, the same as the serial `fold(LINE[i64], …)` over that text.
> 
> I didn't run the tests on a compiler from before the fix. The commit "Known defect: a fold over a rule that takes a type is refused (Part of #5940)" had recorded the refusal just before it.
> 
> Nothing is left to build for #2499, and I found nothing else broken.
Supervisor: 2026-12-28: accepted, nothing left to build; #2499 closed as done by 4f9eeee34d
