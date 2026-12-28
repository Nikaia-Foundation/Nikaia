Result: done
Tests: the probe prints `2`; `nikaia test --known` moved the known defect into `tests/`; about 107 related filters with `--both-settings` passed (the new dependency test failed at first through its own line filter, which I narrowed, and then passed); the filters `dependenc` (45), `package` (82), `librar` (48) and `a_field` (174) passed; full suite not run; nothing rerun on the commits that landed after ec307a3c
Gate: green
Deviation: fixed two things the issue does not name because they blocked it or belonged to it: a list of text after `??` that lowered to Rust that did not compile (own commit 0bce8c69, with a test), and the `?` of another package's published field of code, lost when its ledger is absorbed (in ec307a3c); put back the #5624 known defect that `nikaia test --known` had also moved, as it is not this issue's
Found: a generic struct's field of code called with a concrete type is NK1343 "mismatched types", without any `throws`: `struct Of[T] { run: fn(T) -> T }` / `fn typed(o: Of[i64]) -> i64 { return o.run(1) }` / `println(typed(Of { run: fn(x) { x } }))`
Found: the error set does not travel with a function value (ADR-351 D1), the call is said to fail with `?`: `let f = j.run; return f(1)` and `for f in fs { n += f(1) }`
Found: an optional field of code cannot be called after a null check, NK1171 "`Job` has no method called `run`": `struct Job { run: (fn(i64) -> i64)? }` / `if j.run != null { return j.run(1) }`
Found: a function declared `throws` that throws nothing is `?` for its callers
Found: where `e` is refused with NK2605, a `catch` around `e(..)` is also given NK1134 "Nothing here can fail, so the `catch` has nothing to handle."
Needs: none
Changelog: A stored function that no failing code reaches is called without `throws` or `catch`, and calling a published field of code of another package without `throws` is now refused with NK2605 instead of ending in an internal compiler error.
Issue: complete
Owner: none
Comment: #5624, its known defect `a_loops_handler_that_calls_code_handed_in_returns` already passes on the compiler from before ec307a3c, so `nikaia test --known` can move it; other known defects still name the issue
Friction: compiler rebuilds: the first build with the fix regressed three existing tests, and a second build was stopped and restarted when the dependency gap was found; a `sed` probe over all shapes before building would have saved one
Pushed: local ec307a3cf87c5faa32f3ebc88c601bfd90cb9764
Commit: Stored code that never fails is called without `throws` (Fixes #6001)
Files: tests/compiler/tests/known/a_stored_function_that_never_fails_is_called_without_throws.nika tests/compiler/tests/known/a_stored_function_that_never_fails_is_called_without_throws.stdout crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs tests/compiler/tests/a_list_of_text_beside_a_place_s_copy_is_its_own_text.nika tests/compiler/tests/a_list_of_text_beside_a_place_s_copy_is_its_own_text.stdout crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/throws.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/throws.nika tests/compiler/tests/a_dependencys_field_of_code_can_fail_with_what_nobody_can_name.nika tests/compiler/tests/a_dependencys_field_of_code_can_fail_with_what_nobody_can_name.stdout tests/compiler/tests/a_stored_function_that_never_fails_is_called_without_throws.nika tests/compiler/tests/a_stored_function_that_never_fails_is_called_without_throws.stdout tests/compiler/tests/stored_code_that_never_fails_is_called_in_every_place.nika tests/compiler/tests/stored_code_that_never_fails_is_called_in_every_place.stdout tests/compiler/tests/stored_codes_failure_leaves_a_function_with_one_error.nika tests/compiler/tests/stored_codes_failure_leaves_a_function_with_one_error.stdout

> Nothing of this brief was left unfinished: **#6001 is done.** All three of my commits are on `develop`, the finishing one is `ec307a3c` (`Fixes #6001`), and the working tree is clean. I built nothing new in this session and did not rerun any tests on top of the commits that have landed since.
> 
> ## What works now
> - **Code that never fails:** calling a struct field or kept name of type `fn … throws` needs neither `throws` nor `catch` if no failing code is ever stored there. The issue's probe prints `2`. If failing code is stored, the call is still refused with NK2605, which names the error.
> - **Code that can fail:** the calling function now gets the field's one real error. The same call inside a lambda was an internal compiler error (NK1343) and now works.
> - **Another package's published field:** calling it without `throws` is refused with NK2605 and `?`, and `catch` works on it.
> 
> ## How I checked it
> - **Tests:** `nikaia test --known` moved the known defect into `tests/`, and I added three new tests for this fix. The cases they cover failed on the unfixed compiler.
> - **Related tests:** about 107 test filters, plus all tests matching dependencies, packages, libraries or fields, passed in both settings. I did not run the full suite.
> - **Commit checks:** format, clippy, the warnings check and pre-push were green.
> 
> ## Built beyond the issue
> - **`x?.clone() ?? ["?"]`** produced Rust that did not compile, which blocked this work. I fixed it as its own commit with a test (`0bce8c69`).
> - **Published fields of code** lost their open error set when one package read another's contracts. That fix is in the finishing commit.
> 
> ## Still broken, not touched
> - **Generic field of code:** NK1343 even without any `throws`:
>   ```
>   struct Of[T] { run: fn(T) -> T }
>   fn typed(o: Of[i64]) -> i64 { return o.run(1) }
>   println(typed(Of { run: fn(x) { x } }))
>   ```
> - **Error set lost on the way:** `let f = j.run; return f(1)` and `for f in fs { n += f(1) }` are reported as failing with `?`, though ADR-351 D1 says the set travels with the value.
> - **Optional field of code:** with `struct Job { run: (fn(i64) -> i64)? }`, `if j.run != null { return j.run(1) }` gives NK1171, "`Job` has no method called `run`".
> - **A `throws` function that throws nothing** is still `?` for its callers.
> - **Extra message:** when `e` is refused with NK2605, a `catch` around `e(..)` also gets NK1134, "Nothing here can fail".
> - **#5624:** its known defect `a_loops_handler_that_calls_code_handed_in_returns` already passed on the compiler from before this fix. I left it in `known/` for whoever owns that issue.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
