Result: done
Tests: `nikaia test --both-settings` over 26 `fn(...) throws` programs including the two new ones: 26 passed; after a last edit of one comment line, `code_no_failing_value_reaches_is_called_without_throws` and `lowered_digest_names_its_set` ran again: 2 passed; that test ended in NK1343 on the unfixed compiler; 16 shapes where a failing value reaches the code, run by hand before and after the fix: NK2605 both times; full suite not run
Gate: green (`pre-push.nika` rc 0, with derived, page-examples, area-tests, walk-version and ownership-matrix skipped; clippy and `cargo fmt --check` clean; second `lower-std` changed nothing)
Deviation: the probes now run and print `5` instead of giving NK2605, because ADR-351 D3 and Part I 7.1 say a place no failing value reaches carries the empty set and a call through it cannot fail; this is the issue's own "unless #620" case
Found: a lambda that calls a `throws` function value no failing value reaches still counts as failing: `fn f(g: fn(i64) -> i64 throws) -> i64 { let h: fn(i64) -> i64 = fn(x) { g(x) } … }` gives `error[NK1102]: This lambda can fail, but `fn(i64) -> i64` says the code it names never fails.`
Found: the same in an iterator step: `return xs.iter().map(fn(x) { g(x) }).sum()` gives `error[NK2701]: This function can fail, because a step of what `sum` walks can fail.`
Found: handing a lambda that cannot fail to a `throws` function, which looks at odds with ADR-error-sets-1 D1: `fn h(g: fn(i64) -> i64 throws) -> i64 throws { return g(4) }` with `fn f() -> i64 { return h(fn(x) { x + 1 }) }` gives `error[NK2605]: This function can fail, because `h` can fail.` and `note: `h` can fail with `?`.`
Found: a function value called straight out of a `Vec`: `fn f(gs: Vec[fn(i64) -> i64 throws]) -> i64 throws { return gs[0](4) }` gives `error[NK1245]: The compiler can't tell what type `gs[0](4)` is.`
Needs: none
Changelog: A function without `throws` can call a function value typed `throws` when no failing value reaches it, where the build used to stop with NK1343.
Issue: complete; its expected result was left conditional on #620, and ADR-351 D3 with Part I 7.1 settled it
Owner: none
Comment: none
Friction: small slips in my own first probe programs (an `if {…} return` on one line), which had to be rewritten
Pushed: local e318d4440908ac80653c5a7d970cc54174063bee
Commit: A call of code no failing value reaches hands back its value (Fixes #5712)
Files: tests/compiler/tests/known/code_no_failing_value_reaches_is_called_without_throws.nika tests/compiler/tests/known/code_no_failing_value_reaches_is_called_without_throws.stdout crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_may_fail.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_may_fail.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs tests/compiler/tests/code_a_failing_value_reaches_needs_throws_where_it_is_called.nika tests/compiler/tests/code_a_failing_value_reaches_needs_throws_where_it_is_called.stderr tests/compiler/tests/code_no_failing_value_reaches_is_called_without_throws.nika tests/compiler/tests/code_no_failing_value_reaches_is_called_without_throws.stdout

> A function without `throws` can now call a function value typed `throws` when no failing value ever reaches it. Both probes from the issue print `5`. The fix is committed locally as e318d444 (`Fixes #5712`), after 16ce6c77, which holds the probe alone as a known defect. Nothing is pushed.
> 
> **Cause:** the checker already allowed these calls, but the lowering wrote them without opening the `Result` they hand back. The checker now records such a call and the lowering opens it. This covers a value called by name, a code field and code run in place.
> 
> **How I checked it**
> - The new test `code_no_failing_value_reaches_is_called_without_throws` ended in NK1343 on the old compiler and passes now. It was moved out of the known defects with `nikaia test --known`.
> - I tried 16 shapes where a failing value does reach the code, such as reassignment, a field, a generic, a trait and a tuple. All were NK2605 before the fix and still are. A second new test, `code_a_failing_value_reaches_needs_throws_where_it_is_called`, pins the refusal.
> - 26 tests of programs with `throws` function types, including the two new ones, pass under both settings.
> - Clippy, the format check and `pre-push.nika` are green, and a second `lower-std` changes nothing.
> 
> **Different from the issue:** it expected NK2605 at the call "unless #620 lets the value keep its inferred error set". ADR-351 D3 and Part I 7.1 say exactly that: a place no failing value reaches carries the empty set, and a call through it cannot fail. So the probes are correct programs and now run.
> 
> **Also broken, not fixed:** I re-ran these on the new compiler and did not look for their causes.
> - **A lambda that calls such a value still counts as failing.** The first form is NK1102, the second NK2701:
>   ```nika
>   fn f(g: fn(i64) -> i64 throws) -> i64 {
>       let h: fn(i64) -> i64 = fn(x) { g(x) }
>       return h(4)
>   }
>   // likewise: return xs.iter().map(fn(x) { g(x) }).sum()
>   ```
> - **Handing a lambda that cannot fail to a `throws` function is NK2605.** This looks at odds with ADR-error-sets-1 D1, which gives each call its own set. The message also names the error as `?`:
>   ```nika
>   fn h(g: fn(i64) -> i64 throws) -> i64 throws { return g(4) }
>   fn f() -> i64 { return h(fn(x) { x + 1 }) }
>   ```
> - **Calling a function value straight out of a `Vec` is NK1245**, "can't tell what type":
>   ```nika
>   fn f(gs: Vec[fn(i64) -> i64 throws]) -> i64 throws { return gs[0](4) }
>   ```
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
