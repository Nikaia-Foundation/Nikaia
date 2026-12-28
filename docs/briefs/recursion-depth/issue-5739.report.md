Result: done
Tests: both new tests fail on the old compiler and pass on the new one (`nikaia test --known`, then `--both-settings`); 293 compiler tests filtered on `sync`, `pause` and the related names pass in both settings; 105 Rust `it` tests filtered on `sync` and `paus` pass; full suite not run
Gate: green
Deviation: the fix reaches further than the issue's example, because the cause is the same: `sync(f)` now refuses code that shadows `f` and may pause (before, it was accepted and the program stopped at run time), and allows the parameter under a second name from `let g = f` or a `match` arm (before, NK2202)
Found: none
Needs: none
Changelog: NK2202 now judges each call of code by the binding it stands under, so a `sync` parameter is no longer marked because a later binding of its name may pause, `sync(f)` allows `f` under a second name, and it refuses pausing code that shadows `f`.
Issue: rules-gap, the issue names only the wrong mark on a `sync` parameter, while the same cause also let a pausing shadow through under `sync(f)`, which stopped the program at run time
Owner: none
Comment: #5660, its by-name merge in `promise_of` and `code_known` in `sync.nika` are replaced by a record of each call by its node; its tests still pass
Friction: one `lower-std` of about three minutes was lost to an NK1125 in my own edit of `sync.nika`
Pushed: local 63acd8504620057ec804f5114f34c6dec157634c
Commit: A call of code pauses as the binding it stands under says, not as its name does
Files: tests/compiler/tests/known/a_code_name_bound_again_pauses_as_its_own_type_says.nika tests/compiler/tests/known/a_code_name_bound_again_pauses_as_its_own_type_says.stderr tests/compiler/tests/known/a_name_given_to_a_sync_f_parameter_is_that_parameter.nika tests/compiler/tests/known/a_name_given_to_a_sync_f_parameter_is_that_parameter.stdout crates/nikaia-compiler/src/calls.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/foreign.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/calls.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/foreign.rs crates/nikaia-compiler/src/lowered/sync.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/sync.nika tests/compiler/tests/a_code_name_bound_again_pauses_as_its_own_type_says.nika tests/compiler/tests/a_code_name_bound_again_pauses_as_its_own_type_says.stderr tests/compiler/tests/a_name_given_to_a_sync_f_parameter_is_that_parameter.nika tests/compiler/tests/a_name_given_to_a_sync_f_parameter_is_that_parameter.stdout
Fixes: #5739

> Fixed: NK2202 now judges each call of code by the binding it stands under, not by its name (#5739). The fix is commit `63acd850` with `Fixes #5739`. The known-defect tests went in first, as `96b26930`. Nothing is pushed.
> 
> **What works now**
> - **The issue's case:** with a `sync` code parameter `f` and a later `f` that holds pausing code, only the second call is marked. The same holds in blocks, in f-string holes, inside lambdas, and where a package function has the same name.
> - **Cause:** the type checker recorded calls of code by name, so one name answered for every binding in the function. It now records each call by its place, together with the parameter the code comes from (ADR-277 D6, ADR-288 D31).
> 
> **Beyond the issue's example, from the same cause**
> - **Now refused:** a `sync(f)` function that binds `f` again to pausing code. It used to be accepted, and the program then stopped at run time with "this is a Nikaia compiler bug":
>   ```
>   fn lam(n: i64, f: fn(i64) -> i64, fs: Vec[fn(i64) -> i64]) -> i64 sync(f) {
>     let mut a = f(n)
>     {
>       let f = fs[0]
>       a += f(n)
>     }
>     return a
>   }
>   ```
>   Code that relied on the old acceptance now gets an NK2202.
> - **Now allowed:** a second name of the parameter under `sync(f)`, by `let g = f` or by a `match` arm such as `g => g(n)`. This was wrongly refused.
> 
> **How I checked it**
> - Both new tests failed on the old compiler and pass on the new one. `nikaia test --known` moved them into `tests/`, and I reworded their first lines, which still said "Known defect":
>   - `a_code_name_bound_again_pauses_as_its_own_type_says`
>   - `a_name_given_to_a_sync_f_parameter_is_that_parameter`
> - 293 compiler tests around `sync` and pausing pass in both settings, as do 105 Rust tests.
> - Clippy passes, and so does pre-push, including its 1334 expectation tests. A second `lower-std` changed nothing. I did not run the full suite.
> 
> Nothing is left of the issue. No new Rust was written by hand; the `.rs` changes are lowered output.
