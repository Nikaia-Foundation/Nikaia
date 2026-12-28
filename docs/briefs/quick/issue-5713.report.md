Result: done
Tests: `an_untyped_lambda_handed_to_a_type_variable_names_its_argument` fails on the old binary (NK1343) and passes on the new one; `a_let_lambda_typed_before_a_type_variable_takes_it_is_kept` passes, and its program ran on the old binary too; `nikaia test --both-settings` with the filters lambda, code, a_type_variable: 268 passed, 0 failed on the final build (290 passed with two more filters, on the build before the last one-line change); about 40 probe programs before and after: only NK1343 cases became NK1245 (one that was already refused gained a second NK1245), nothing that ran is refused; full suite not run
Gate: green (pre-push, unproved sites, clippy; the last pre-push was cut off in its warnings step by the one-hour limit of my combined run, and that step was then run alone)
Deviation: the known defect was committed alone before the fix commit, but only after the fix was written and built, and its `.stderr` was taken from the fixed binary's output and read through, not written beforehand
Deviation: the refusal covers every parameter declared as a type variable that the call binds to a function type (`insert`, own generic methods and functions, a second name, a reassigned lambda), not only `push`, because they had the same cause
Found: `let mut hs = []`, `let g = fn(x) { x }`, `hs.push(g)`: "error[NK1343]: Internal compiler error." with "Rustc output: type annotations needed."
Found: `fn num(a: i64) -> i64 { a }`, `let g = fn(x) { x }`, `println(num(g))`: "error[NK1343]: Internal compiler error." with "Rustc output: mismatched types."
Found: `fn show[T](a: T, n: i64) -> i64 { n }`, `let g = fn(x) { x }`, `println(show(g, 1))`: "error[NK1343]: Internal compiler error." with "Rustc output: type annotations needed."
Found: `let xs = [1, 2]`, `let g = fn(x) { x }`, `println(xs.iter().map(g).sum())`: "error[NK1343]: Internal compiler error." with "Rustc output: type annotations needed."
Found: `fn both[T](keep a: T, keep b: T) -> Vec[T] { [a, b] }`, `let g = fn(x: i64) { x }`, `println(both(fn(x: i64) { x }, g).len())`: "error[NK1343]: Internal compiler error." with "Rustc output: mismatched types."
Found: `let g = fn(x) { x.nope() }`, `let h: fn(i64) -> i64 = g`, `println(h(1))`: "error[NK1343]: Internal compiler error." with "Rustc output: no method named `nope` found for type `i64` in the current scope."
Found: `let g = fn { 3 }`, `println(g())`: "error[NK1245]: The compiler can't tell what type `…` is.", which names nothing the user wrote
Found: `let h = fn((a, b)) { a }`, never used: "error[NK1245]: The compiler can't tell what type `__nikaia_tuple31` is.", an internal name (`check_core_stmt_lambda_untyped`)
Found: `b.put(if b.xs.is_empty() { g } else { fn(x) { x } })` over an own generic `struct B[T]`, with `let g = fn(x) { x }`: "error[NK1245]: The compiler can't tell what type `g(__handed493_0)` is.", an internal name
Needs: supervisor decision: should `hs.push(g)` over a `Vec[fn(i64) -> i64]` type an untyped `g` under ADR-lambdas-v2 D5, since `hs.push(fn(x) { x })`, `hs.push((1, g))`, `[g]` and `let h: fn(i64) -> i64 = g` are accepted? I built NK1245 as the issue says; it can be relaxed later
Changelog: A lambda without parameter types that is bound by `let` and pushed into a list of functions is now refused with NK1245 at the `let`, which names the type to write, instead of ending in an internal compiler error (NK1343).
Issue: rules-gap: the issue takes NK1245 from Part I 5.3 and D5, but neither says whether a type variable bound to a function type counts as a parameter "of a known function type"
Owner: none
Comment: none
Friction: chaining the build cycle, tests, pre-push and clippy into one background run, which hit the one-hour limit and had to be finished in a second run; an unproved overflow site found only after the first build cost a second cycle
Pushed: local cc77429700b8ceb99fc004d4c8057dd5ddd0c11b
Commit: An untyped lambda bound by `let` and handed to a type variable is NK1245, not NK1343
Files: tests/compiler/tests/known/an_untyped_lambda_handed_to_a_type_variable_names_its_argument.nika tests/compiler/tests/known/an_untyped_lambda_handed_to_a_type_variable_names_its_argument.stderr crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_let_lambda_typed_before_a_type_variable_takes_it_is_kept.nika tests/compiler/tests/a_let_lambda_typed_before_a_type_variable_takes_it_is_kept.stdout tests/compiler/tests/an_untyped_lambda_handed_to_a_type_variable_names_its_argument.nika tests/compiler/tests/an_untyped_lambda_handed_to_a_type_variable_names_its_argument.stderr
Fixes: #5713

> The probe from "a lambda without parameter types bound by an untyped `let` and pushed into a list of code" (#5713) now gives NK1245 for `x` instead of the internal error NK1343. The issue is finished: two local commits, not pushed, the last one with `Fixes #5713`.
> 
> ## What works now
> - **The error:** it stands at the `let`, appears once however often `g` is pushed, and names the type to write: `let g: fn(i64) -> i64 = …`.
> - **Cause:** `push` declares its parameter as a type variable. Neither the look-ahead at the `let` nor the argument check gave `g` a type, so nothing kept it as a function value.
> - **Wider than `push`:** any parameter declared as a type variable had the defect. The refusal also covers `insert` on a map, your own generic functions and methods, a second name (`let k = g`) and a reassigned lambda.
> - **Still accepted:** a lambda that a struct field types, before or after the push, and one an earlier typed use already kept.
> - **Where:** `check_core_args_lambda_untold` in `check_core_args.nika`.
> 
> ## How I checked it
> - The known-defect test failed on the old binary and passes on the new one. `nikaia test --known` moved it into `tests/`.
> - A second test pins the cases that stay accepted.
> - I ran about 40 probe programs before and after. NK1343 became NK1245 in the affected ones, and nothing that ran before is refused.
> - The last run of related tests passed (268, both settings). Pre-push, clippy and the unproved-sites check are green. One combined run hit its time limit, so I ran its last two steps, warnings and clippy, separately.
> 
> ## For the supervisor to decide
> I followed the issue, which expects NK1245. But `hs.push(fn(x) { x })`, `hs.push((1, g))`, `[g]` and `let h: fn(i64) -> i64 = g` are all accepted. One could read D5 as typing `hs.push(g)` as well. The refusal can be relaxed later without breaking programs.
> 
> ## Also broken, not fixed
> - **Still NK1343:**
>   - `let mut hs = []`, then `let g = fn(x) { x }` and `hs.push(g)`
>   - `num(g)` with `fn num(a: i64)`, same `g`
>   - `show(g, 1)` with `fn show[T](a: T, n: i64)`, same `g`
>   - `xs.iter().map(g).sum()`, same `g`
>   - `both(fn(x: i64) { x }, g)` with `fn both[T](keep a: T, keep b: T)`, where `g` has its type written
>   - `let g = fn(x) { x.nope() }`, then `let h: fn(i64) -> i64 = g`
> - **Refused with an unhelpful name:** `let g = fn { 3 }`, then `println(g())`, gives NK1245 for a type called `…`.
> - **Internal names shown to the user:**
>   - `let h = fn((a, b)) { a }`, never used, says `__nikaia_tuple31`.
>   - Handing a choice that contains `g` to a generic method of your own says `g(__handed493_0)`.
