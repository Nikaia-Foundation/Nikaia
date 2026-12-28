Result: done
Tests: `nikaia test --both-settings --project tests/compiler --filter a_librarys_warning_names_its_file_and_no_test_program`: 1 passed, 0 failed; no fails-before run, since the defect was already gone on `develop` and I did not look for the commit that fixed it
Gate: green
Deviation: no compiler change for item 1 of *To build*, because no shape I tried still misplaced the warning (alone, batched, cold, cached, both settings, `--deny-warnings`, with and without a library `test` block); only the test of item 2 was built
Found: none
Needs: none
Changelog: none
Issue: wrong I1, the defect the issue describes was already gone on `develop`, as its comment of 2026-12-24 says, but item 1 of *To build* still orders the fix; it also does not say whether `nikaia test` must show a library's warning when the library has no `test` block (today only `nikaia build` shows it then)
Owner: none
Comment: none
Friction: the nested control program's pinned `.stderr` was written by hand with spaces where the compiler keeps the source's tab, which cost one extra bless and run
Pushed: local 730fbb225376df49c3a0e2bfa5d9d34c589f60ba
Commit: A library's warning names its own file, and no test program's stderr holds it (Fixes #1059)
Files: tests/compiler/tests/a_librarys_warning_names_its_file_and_no_test_program.nika tests/compiler/tests/a_librarys_warning_names_its_file_and_no_test_program.stdout

> The misplaced library warning (#1059) no longer happens on `develop`, so I changed no compiler code. I added the missing test and committed it locally with `Fixes #1059`.
> 
> **What works now**
> - I built scratch projects whose library has unused parameters in two files, including a generic function like the one in the issue.
> - I ran them cold and cached, one program alone and in a larger set, at both settings, under `--deny-warnings`, and with and without a `test` block in the library.
> - The library's warning never appeared in a test program's stderr. `nikaia build` names it once, at the right place in `src/main.nika` or `src/beside.nika`.
> 
> **The new test** is `tests/compiler/tests/a_librarys_warning_names_its_file_and_no_test_program.nika`:
> - Eight programs call the library and pin an empty `.stderr`. A ninth pins a warning of its own; it failed while its pinned text was slightly wrong, so the comparison does read what the build says.
> - It passes with `--both-settings`, and pre-push is green.
> 
> **Not done:** I have no run showing the test failing on an unfixed compiler. The defect was already gone and I did not look for the commit that fixed it.
> 
> **For the supervisor to know:** `nikaia test` mentions the library's warning only when the library has a `test` block of its own. Without one, only `nikaia build` shows it. The issue does not say which command must show it, so I left that alone and pinned the current behaviour.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
