Result: done
Tests: the issue's probe and three variants (list from `cli::args()`, guards `>= 3` and `> 2 && ...`) pass `nikaia check --unproved-checks=error` on HEAD's binary, and with the guard weakened to `== 2` `s[2]` is still refused with NK1313; the new test `a_match_guard_on_a_length_proves_an_index_in_a_lambda` passes with `--both-settings`; fails-before: `target/release/nikaia` (2026-12-26 13:32, before the fix) leaves the four lambda indexes `checked` in `check --bounds` that the test's `.bounds` records as `proved` (compared by report, the test itself was not run on that binary)
Gate: green
Deviation: no known-defect commit under `tests/known/`, because the probe already passes on `develop` and the issue's first item then asks only for a pinning test; the fixing commit 4d6b429513 (#5218) is named from its message and from binaries before and after it, not by building its parent
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Pushed: local e337aed9164608383bc07054e41d41562d6fb4f1
Commit: Test: a match arm's guard on a length proves the indexes inside a lambda
Files: tests/compiler/tests/a_match_guard_on_a_length_proves_an_index_in_a_lambda.bounds tests/compiler/tests/a_match_guard_on_a_length_proves_an_index_in_a_lambda.nika tests/compiler/tests/a_match_guard_on_a_length_proves_an_index_in_a_lambda.stdout
Fixes: #5801

> The defect in "A match-arm guard on a length is not used inside a closure" (#5801) was already fixed on `develop`. I changed no compiler code and only added a test that pins the behaviour, in local commit `e337aed916` (`Fixes #5801`).
> 
> **What works now:** the issue's probe passes `nikaia check --unproved-checks=error` on a binary built from HEAD. It also passes when the list comes from the command line, and with the guards `>= 3` and `> 2 && …`. With the guard weakened to `== 2`, `s[2]` is still refused with NK1313, so it really is the guard that proves the index.
> 
> **What fixed it:** `4d6b429513`, "bounds: a lambda's body is walked where it is made" (#5218). Before that commit the bounds walk never entered a lambda, so a guard inside one was never seen. I named it from its commit message and from binaries built before and after it. I did not build its direct parent to confirm.
> 
> **The test:** `tests/compiler/tests/a_match_guard_on_a_length_proves_an_index_in_a_lambda.nika`, with `.stdout` and `.bounds` files. It covers:
> - the issue's shape in a lambda
> - a `>=` guard in a lambda
> - the same match in a named function
> - a guard one item too short, whose index must keep its check
> 
> **How I checked it:**
> - The test passes on HEAD's binary under both settings.
> - `target/release/nikaia`, built before the fix, leaves the four indexes in the first two lambdas unproved, so its bounds report differs from the recorded one. It proves the named function's index, just as the issue describes.
> - `pre-push` ran with nothing red.
> 
> **Different from the issue:** I did not go through `tests/known/`, because the probe already passes. The issue's first item asks for only a pinning test in that case.
> 
> Nothing is left to do on this issue.
