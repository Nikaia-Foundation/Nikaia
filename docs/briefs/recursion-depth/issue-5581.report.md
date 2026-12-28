Result: done
Tests: `nikaia test --both-settings --project tests/compiler --filter _report`: 18 passed, 0 failed (at that time the new test had no `.stdout`); `--filter stack_report_parts_pushed` again with its `.stdout`: 1 passed; the compiler at 89f94270c3 gives E for all 14 recursive shapes of the new test; `check --stack` E counts before/after: json 0/0, toml 0/0, yaml 12/6, parser-generator 90/80; full suite not run
Gate: green
Deviation: `mem::take` does not exist in `std`, so `pop`, `remove` and `swap_remove` were covered beside `drain` (`remove` and `swap_remove` have no test); that a build without the reports costs the same was read from the call sites, not measured, because the callgrind comparison hit its time limit
Found: none
Needs: none
Changelog: `nikaia check --stack` and `--terminates` now find a measure for a recursion into parts that were pushed into a list, taken out of one with `drain` or `pop`, or walked with `for mut`, as long as nothing new is put in on the way.
Issue: wrong I-number not looked up in docs/issues.md: the issue names "`mem::take`-like calls of `std`", but `std` has no `mem::take`; it gives 74 E for parser-generator, measured 90 at 89f94270c3
Owner: none
Comment: #4786, 86 functions of yaml and parser-generator are still E: 56 through an unknown call (51 of them of a function value) and 30 with no measure found, such as `find_cycles_dfs`, `ends_exact` and `literal_only`, whose causes were not looked into
Friction: a callgrind comparison of `check` on yaml ran into its time limit without a result, where a search for the callers answered the question; one extra build because the first gave false D for pushes of a new value
Pushed: local 3e0552162c322188370f02c1973949fe05a0f768
Commit: A recursion into parts pushed into a list, taken out of one or walked with for mut has a measure (Fixes #5581)
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/recursion.rs crates/nikaia-compiler/src/lowered/recursion_parts.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/recursion.nika crates/nikaia-compiler/src/recursion_parts.nika tests/compiler/tests/stack_report_parts_pushed.nika tests/compiler/tests/stack_report_parts_pushed.stdout
Fixes: #5581

> Issue #5581 is finished and committed locally as `3e055216` (`Fixes #5581`), not pushed.
> 
> **What works now**
> - **Pushed parts:** a recursion has a measure when its parts were put into a list with `push`, `insert` or `extend`. This also holds when a function does it through its `mut` parameter.
> - **Parts taken out:** parts from `drain` and `pop` have a measure too. `remove` and `swap_remove` follow the same rule, but no test covers them.
> - **`for mut`:** parts walked this way have a measure as long as nothing new is put in. Assigning a number, a text or a variant that holds no struct doesn't count as putting something in.
> - **Named functions:** `tags_fit`, `merge` and `collect_calls_in` are now D.
> 
> **How I checked it**
> - **New test:** `stack_report_parts_pushed` has six shapes that come out D and eight counter-examples that stay E. It passes with both settings, and the old compiler reports all 14 as E.
> - **False proofs:** my first build wrongly gave D to counter-examples that push a new value. I fixed that, then tried about a dozen further programs (closures, aliases, replaced fields, second loop turns) and found no other false D.
> - **Other checks:** the 18 tests matching `_report`, clippy, the unproved check and pre-push are green. I did not run the full suite.
> - **Build cost:** only the `--stack` and `--terminates` reports call the changed code, so ordinary builds shouldn't get slower. I know this from the call sites; a callgrind comparison ran out of time.
> 
> **E counts from `--stack`**
> 
> | Package | Before | After |
> |---|---|---|
> | json | 0 | 0 |
> | toml | 0 | 0 |
> | yaml | 12 | 6 |
> | parser-generator | 90 | 80 |
> 
> The issue quotes 74 for parser-generator; I measured 90 on this branch before my change. Of the 86 still E, 56 are calls through unknown code (51 of them function values in parser-generator). The other 30 have no measure, for example `find_cycles_dfs`, `ends_exact` and `literal_only`; I did not look into why.
> 
> **Different from the issue**
> - **`mem::take`:** `std` has no such function, so I covered `pop`, `remove` and `swap_remove` instead.
> - **Worklists:** a function that puts its whole parameter into a list and pops it again (`let mut todo = [n]`, then `queue(todo.pop())`) stays E. What it pops can be `n` itself, so the recursion need not end.
> 
> **Something odd I noticed:** the compiler suggests removing `mut` in the code below, because it accepts `drain()` on a name without `mut`. That fits its current rules, but it is surprising for a call that empties the list.
> ```nika
> let mut n = n
> for k in n.kids.drain() { … }
> ```
