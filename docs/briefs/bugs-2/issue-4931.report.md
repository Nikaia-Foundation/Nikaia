Result: done
Tests: `a_list_of_code_may_pause_whichever_element_stands_first` drew 16 NK1154 on the unfixed compiler, passes now and was moved into `tests/` by `nikaia test --known`; new `a_list_of_code_of_two_types_is_refused` pins the refusal; 1054 related `tests/compiler` programs pass with `--both-settings` on the final code; 66 `it` tests (specification, list_literal, function_types, integer_widening, float_literals) passed before the last small reordering in `check_core_args.nika` and were not run again; the second `lower-std` changed nothing
Gate: green
Deviation: code that fails beside code that does not, and mixed code beside a `null`, follow the same rule though the decision names only pausing, because the cause is the same and ADR-277 D7 treats both alike; the known-defect test was changed after its commit (an index line that hits another defect removed, a few cases added); scratch edits were applied with small Python scripts, none committed
Found: calling an element of a list of code by index is refused, on the unfixed compiler too: `let a = [fn(x: i64) { x + 1 }, fn(x: i64) { x }] ⏎ println(f"{a[0](3)}")` gives "error[NK1245]: The compiler can't tell what type `a[0](3)` is."
Found: a list with a `null` moves a lambda out of its name, first seen on the unfixed compiler: `let r = fn(x: i64) { x + 1 } ⏎ let a = [r, null] ⏎ println(f"{a.len()} {r(3)}")` gives "error[NK1343]: Internal compiler error." with "Rustc output: borrow of moved value: `r`."
Found: a list or tuple of code bound to a name before does not join a list whose code may pause, on the unfixed compiler too: `let t = [fn(x: i64) { x + 1 }] ⏎ let a = [[fn(x: i64) { time::sleep(0.millis()) ⏎ x }], t]` gives "error[NK1343]: Internal compiler error." with "Rustc output: mismatched types."; with `t` first it is NK1154, so this shape still depends on the order
Found: a bound list of `sync` code does not go where a list of code that may pause is declared, seen on the fixed compiler only: `let t: Vec[fn(i64) -> i64 sync] = [fn(x) { x + 1 }] ⏎ let a: Vec[fn(i64) -> i64] = t` gives "error[NK1343]: Internal compiler error." with "Rustc output: mismatched types."
Found: a pausing lambda in a list declared `sync` is refused without a code and with a wrong reason, where ADR-277 D7 names NK2206: `let a: Vec[fn(i64) -> i64 sync] = [fn(x: i64) { time::sleep(0.millis()) ⏎ x }]` gives "error: This lambda calls `time::sleep`, which can pause, but the compiler knows nothing about what the lambda is passed to, so it can't let it pause."
Needs: none
Changelog: A list literal without a written type that mixes code that pauses or fails with code that does not now holds code that may, whichever element stands first; it was NK1154 unless the first element allowed the most.
Issue: complete
Owner: none
Comment: none
Friction: the driver's merge held the checkout at the start for about 25 minutes, and three compiler build cycles were needed, one because the fitting closure lacked its type and one because reassigning `walked` before a loop made one index unproved
Pushed: local e545321753dd5f8ded7f400d03505b29ac513638
Commit: A list of code that pauses and code that does not holds code that may pause, whichever stands first
Files: tests/compiler/tests/known/a_list_of_code_may_pause_whichever_element_stands_first.nika tests/compiler/tests/known/a_list_of_code_may_pause_whichever_element_stands_first.stdout crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered/emit_expr.rs docs/specification/10-nikaia-light.md docs/specification/adr/adr-135.md tests/compiler/tests/a_list_of_code_may_pause_whichever_element_stands_first.nika tests/compiler/tests/a_list_of_code_may_pause_whichever_element_stands_first.stdout tests/compiler/tests/a_list_of_code_of_two_types_is_refused.nika tests/compiler/tests/a_list_of_code_of_two_types_is_refused.stderr
Fixes: #4931

> "Whether a list without a written type may mix code that pauses and code that does not" (#4931) is finished. It's in two local commits, not pushed: `6c264d58ab` (the known defect) and `e545321753` (the fix, with `Fixes #4931`).
> 
> ## What works now
> - **Both orders give the same list:** a list that mixes code that pauses with code that doesn't now holds code that may pause, whichever stands first. The issue's probe prints 3 and 4, and the swapped one prints 4 and 3.
> - **What it covers:** lambdas, named functions, choices, names bound by `let`, and tuples or lists written out as elements.
> - **Real mismatches:** code that differs in a parameter or result is still NK1154.
> - **The rule is written down** in ADR-135 D1 and Part I 4.5.
> 
> **The cause** was the one the issue traced: each element was checked against the first one's type. The compiler now works out what any element may do before comparing them. No Rust was written by hand.
> 
> ## How I checked it
> - The new test was refused with 16 NK1154 errors on the unfixed compiler. It passes now and moved into `tests/` with `nikaia test --known`. A second test pins the refusal.
> - 1,054 related tests pass under both settings, as do the 66 specification and type tests I ran before a last small reordering in `check_core_args.nika`.
> - Clippy, pre-push and the prover count are green on the final code.
> 
> ## Wider than the issue says
> - **Code that fails** had the same dependence on order, so it follows the same rule (ADR-277 D7).
> - **Mixed code beside a `null`** was refused in both orders and now works.
> - I removed one line from the known-defect test after committing it, because it hit the first defect below, and added a few cases.
> 
> ## Also broken, not touched
> The first three also fail on the unfixed compiler; I ran the last only on the fixed one.
> 
> 1. **Calling a list element by index** is NK1245, even for plain code:
>    ```nika
>    let a = [fn(x: i64) { x + 1 }, fn(x: i64) { x }]
>    println(f"{a[0](3)}")
>    ```
> 2. **A list with a `null` takes a lambda away from its name**, giving NK1343, "borrow of moved value". `[(1, r)]` is fine.
>    ```nika
>    let r = fn(x: i64) { x + 1 }
>    let a = [r, null]
>    println(f"{a.len()} {r(3)}")
>    ```
> 3. **A list or tuple of code already bound to a name can't join one that may pause.** With the pausing code first it is NK1343; the other way round it is NK1154, so this case still depends on order.
>    ```nika
>    let t = [fn(x: i64) { x + 1 }]
>    let a = [[fn(x: i64) { time::sleep(0.millis())
>        x }], t]
>    ```
> 4. **A list of non-pausing code can't go where pausing is allowed.** This is NK1343, probably the same cause as 3:
>    ```nika
>    let t: Vec[fn(i64) -> i64 sync] = [fn(x) { x + 1 }]
>    let a: Vec[fn(i64) -> i64] = t
>    ```
> 
> One message is also misleading: a pausing lambda in a list declared `Vec[fn(i64) -> i64 sync]` is rightly refused. The error has no code, though, and says the compiler "knows nothing about what the lambda is passed to"; ADR-277 D7 names NK2206 for this.
