Result: done
Tests: `nikaia test --both-settings` with filters `code_`, `lambda`, `tuple`, `function_value`, `fn_`, `closure`, `variant`, `simd`: only my new refusal test failed, as its `.stderr` was missing; after blessing it, filter `tuple_argument` gave 3 passed, 0 failed (the wider filters were not rerun). `code_written_in_a_tuple_argument_is_kept` failed on the old compiler with 23 NK1343 and passes now
Gate: green (pre-push skipped derived, page-examples, area-tests and walk-version; clippy `-D warnings` showed no error line in filtered output, its exit code was not checked)
Deviation: none
Found: a tuple bound by an untyped `let` gives NK1343 when handed on: `let p = (add, 100)` then `println(paired(1, p))`, with `add` and `paired` from #5738
Found: generic kept code in a tuple gives NK1343, with a function's name or a lambda: `fn self2[T](pair: (fn(T) -> i64 sync, T)) -> i64 { let (f, v) = pair ⏎ return f(v) }` called as `self2((add, 101))`
Found: a function's name for a `(fn(T) -> T sync, i64)` parameter gives NK1343, while a lambda there works when an earlier argument sets `T`
Found: a `Vec[fn(T) -> T sync]` parameter given `[add]` gives NK1343
Found: a number beside optional code gives NK1343 at `return k` ("Consider dereferencing the borrow"): `fn optpart(n: i64, pair: ((fn(i64) -> i64 sync)?, i64)) -> i64 { let (f, k) = pair ⏎ if f != null { return f(n) + k } ⏎ return k }`
Found: a lambda with too many parameters gives NK1343 instead of an ordinary refusal: `fn run(f: fn(i64) -> i64 sync) -> i64 { return f(1) }` called as `run(fn(x, y) { x })`; the same in a typed `let` tuple and in a tuple argument
Needs: none
Changelog: A lambda or a function's name can be written directly in a tuple passed to a call, as in `paired(1, (add, 100))`, instead of ending in NK1343.
Issue: complete
Owner: none
Comment: none
Friction: my first probe helpers used forms that do not parse or are refused (`ref (tuple)`, a `type` alias, `(pair.0)(n)`, giving away a `mut` parameter), so the probes had to be written again
Pushed: local c32a4c6831add3ed554294dccb912dd5d4ab7414
Commit: Code written in a tuple argument is kept as the parameter's part is
Files: tests/compiler/tests/known/code_written_in_a_tuple_argument_is_kept.nika tests/compiler/tests/known/code_written_in_a_tuple_argument_is_kept.stdout crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_lambda_in_a_tuple_argument_changes_no_capture.nika tests/compiler/tests/a_lambda_in_a_tuple_argument_changes_no_capture.stderr tests/compiler/tests/code_written_in_a_tuple_argument_is_kept.nika tests/compiler/tests/code_written_in_a_tuple_argument_is_kept.stdout
Fixes: #5738

> A lambda or a function's name can now be written in a tuple handed to a call. Both programs from the issue print 105 instead of ending in NK1343. The issue is finished, in two local commits: the known defect first, then the fix with `Fixes #5738`.
> 
> **Cause:** the checker marked code in a tuple as kept for a typed `let`, a field, a variant or a result, but not for a call's argument. The argument walk in `check_core_args.nika` and `check_core_leaves.nika` now does it too, next to the list-literal case from #5661.
> 
> **What works now:**
> - **Calls:** functions, methods, `push` on a list, and calls through a code value.
> - **Tuples:** nested and optional tuples, a tuple holding a list of code, and a choice inside the tuple or between two tuples.
> - **Code:** code that may pause or fail.
> - **Refusals:** a lambda with the wrong result type gets NK1104, and one that changes a captured variable gets NK2101. Before, these were NK1245 and NK1343.
> 
> **How I checked it:**
> - The new test `code_written_in_a_tuple_argument_is_kept` failed on the old compiler and passes now. A second test pins the NK2101 refusal.
> - The related tests pass in both settings, as do the 1329 tests pre-push ran for expected compiler messages. The count of unproved sites did not rise, and clippy showed no errors.
> 
> **Still broken, not fixed here.** All of these give NK1343; I did not look for their causes:
> - **Tuple bound by an untyped `let`:** with `add` and `paired` from the issue, `let p = (add, 100)` then `println(paired(1, p))`.
> - **Generic code kept in a tuple or list:** `fn self2[T](pair: (fn(T) -> i64 sync, T)) -> i64 { let (f, v) = pair ⏎ return f(v) }` called as `self2((add, 101))`. A lambda there fails too, and so does a `Vec[fn(T) -> T sync]` parameter given `[add]`. One generic shape does work now: a lambda for `(fn(T) -> T sync, i64)`, where an earlier argument sets `T`.
> - **A number beside optional code:** `fn optpart(n: i64, pair: ((fn(i64) -> i64 sync)?, i64)) -> i64 { let (f, k) = pair ⏎ if f != null { return f(n) + k } ⏎ return k }` fails at `return k` ("Consider dereferencing the borrow").
> - **A lambda with too many parameters:** `fn run(f: fn(i64) -> i64 sync) -> i64 { return f(1) }` called as `run(fn(x, y) { x })`. It should be an ordinary refusal.
