Result: done
Tests: `nikaia test --both-settings --project tests/compiler` on the final binary, by filter: `a_local_an_outer` 1 passed, `a_view_an_inner_block` 2, `lent` 307, `view` 639 (63 from their last run), `watched` 11, `change` 182 (18 from their last run), 0 failed; `nikaia test --known` passed the known defect and moved it; all nine refused shapes gave NK1343 on the old binary; the full suite was not run
Gate: green
Deviation: I corrected the known defect's `.stderr` after its commit `3b7ce0c134`, because I had written the source line `19 | }` by hand where the renderer prints `...`, the error itself is unchanged; I also ran `nikaia lower` for a cost measurement inside the checkout, which wrote six files there, and removed exactly those six after their creation times matched my runs
Found: `v = View { t: t }; t = make(3); t.name.push_str("!")` in an inner block passes the check and ends in NK1343, rustc saying "`t` does not live long enough"; an outer `t` given a new value in the inner block also ends in NK1343
Found: `let mut s: ref String = "x"; let t = f" q{1} "; s = t.trim(); names.push(t)` ends in NK1343 also without an inner block, and so does changing `t` in place of moving it
Found: NK2305 is reported in flat code although `v` is given a new value before it is read, a false refusal that was there before this fix
Found: `let j = k ?? return later.fall[name]` without `?.clone()` passes the check and ends in NK1343 mismatched types, while a plain `return m[k]` is refused with NK1102
Found: `scripts/where.nika -- NK2305` crashes with `not valid UTF-8: a_catch_handles_a_walk_of_a_failing_sequence.stdin:2`
Found: a `ref Tree` parameter put into a local `let mut` `View { t: first }` that is later given a new value is refused with NK2302 "keeps `first` after this call" although it never leaves the function, possibly by design
Needs: none
Changelog: Moving or changing a value in an inner block while an outer variable still views it and is read after that block is now reported as NK2305 at that place, instead of failing in rustc with NK1343.
Issue: complete
Owner: none
Comment: none
Friction: a small restructuring after the first good build cost another full lower-std and build cycle and a rerun of the test filters, and my 590 s limit cut off the first pre-push run, which then had to be run again
Pushed: local 998eb7b607eefeb32fe1d3389905c28ce807577e
Commit: A view an inner block gives an outer variable is read after the block too (Fixes #5446)
Files: tests/compiler/tests/known/a_local_an_outer_variable_views_is_moved_in_an_inner_block.nika tests/compiler/tests/known/a_local_an_outer_variable_views_is_moved_in_an_inner_block.stderr crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/view_changes.nika tests/compiler/tests/a_local_an_outer_variable_views_is_moved_in_an_inner_block.nika tests/compiler/tests/a_local_an_outer_variable_views_is_moved_in_an_inner_block.stderr tests/compiler/tests/a_view_an_inner_block_gives_an_outer_variable_is_read_after_it.nika tests/compiler/tests/a_view_an_inner_block_gives_an_outer_variable_is_read_after_it.stderr tests/compiler/tests/a_view_an_inner_block_gives_that_nothing_reads_after_it.nika tests/compiler/tests/a_view_an_inner_block_gives_that_nothing_reads_after_it.stdout

> The program from "a local lent to an outer variable and then moved while the view is still read is refused by Rust" (#5446) now gets the compiler's own error. NK2305 says "`push` gets `t`, but `v` still reads its text afterwards", instead of rustc failing with NK1343. The fix is committed locally as `998eb7b607` with `Fixes #5446`, after the known defect alone in `3b7ce0c134`. Nothing is pushed, and nothing of the issue is left.
> 
> **The cause and the fix**
> - The check in `view_changes.nika` looked for the next read of `v` only inside the block that gave it the view.
> - It now also knows what reads the variable once that block is left: past its end, by `continue`, or by `break`. A loop's next turn counts first. If the variable is given a new value before it is read, there is no error.
> - This catches more than the issue's program: `while` conditions, `match` and `if` arms, `v.t = t`, `all.push(t)`, and changing `t` instead of moving it.
> 
> **How I checked it**
> - `nikaia test --known` moved the known defect into `tests/`.
> - A new test holds nine refused programs, all of which gave NK1343 on the old compiler. A second one holds neighbouring programs that must stay accepted.
> - The related tests pass under both settings (filters `a_local_an_outer`, `a_view_an_inner_block`, `lent`, `view`, `watched` and `change`). Clippy and pre-push are green, including all 1364 expected-error tests.
> - The compiler's own sources give no false errors. The instruction count of `lower` on two programs is practically unchanged.
> 
> **One correction to the test:** in the known defect's `.stderr` I had written the source line `19 | }` by hand where the compiler prints `...`. I fixed that line; the error itself is unchanged.
> 
> **Other things I saw broken, not fixed**
> - **Giving `t` a new value in the inner block** still ends in NK1343: `v = View { t: t }; t = make(3); t.name.push_str("!")`. The same happens when `t` is an outer variable given a new value in the inner block.
> - **A trimmed text whose owner is moved** gives NK1343 even without an inner block. Changing the owner instead does the same.
>   ```
>   let mut s: ref String = "x"
>   let t = f" q{1} "
>   s = t.trim()
>   names.push(t)
>   ```
> - **A false error in flat code:** NK2305 is reported although `v` is given a new value before it is read. This was there before the fix.
> - **A map read through `?? return`:** `let j = k ?? return later.fall[name]` without `?.clone()` passes the check and ends in NK1343 (mismatched types). A plain `return m[k]` is correctly refused with NK1102.
> - **`scripts/where.nika -- NK2305` crashes** with `not valid UTF-8: a_catch_handles_a_walk_of_a_failing_sequence.stdin:2`, because it reads every file in the tests folder.
> - **Possibly intended:** a `ref Tree` parameter put into a local `let mut` `View` that is later given a new value is refused with NK2302 ("keeps `first` after this call"), although it never leaves the function.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
