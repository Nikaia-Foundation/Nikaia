Result: done
Tests: the issue's probe printed NK1343 before and prints `2` and `2` now; both new tests (`a_pausing_step_over_a_list_literal_in_the_chain`, `a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk`) failed with NK1343 on the unfixed compiler and were moved into `tests/` by `nikaia test --known`; 240 related `tests/compiler` programs passed with `--both-settings`; 77 `it` tests passed (pausing_steps, expressions, pausing, pausing_lambdas, held_across_a_pause, parallel_walks); clippy passed
Gate: green
Deviation: the fix covers more than the probe (lists made by a call or read from a field, `for`, `zip`, steps that pause and fail, `io::lines().zip(..)`), because the same fault sat at each of those sites; the known defects went in as two tests, not one; `nikaia fmt`'s changes to lines of `emit_core_calls.nika` that are not mine were left out
Found: a chain kept in a name over a list made in it is NK1343 even without a pause, before and after this commit: `fn main() throws {` / `let s = [1, 2].iter().map(fn(y) { y + 1 })` / `for y in s { println(y) }` / `}`, `nikaia run`: "internal compiler error", "rustc output: temporary value dropped while borrowed"; I expected `2` and `3` or a refusal in Nikaia's terms, and did not look up which the specification says; not compared with #4951 or #5578, whose texts I did not have
Found: a correct program with a pausing step warns `warning: Unreachable call.`: `use std::time` / `fn slow(x: i64) -> i64 {` / `time::sleep(1.millis())` / `return x` / `}` / `fn main() throws {` / `let a = [1, 2].iter().map(fn(x) { slow(x) }).collect()` / `println(a.len())` / `}` prints the warning, then `2`; expected `2` alone; cause: the generated `Err(__nikaia_error) => Err(__nikaia_error)` arm over `Infallible` in `emit_core_calls.nika`, as a small Rust program with the same arm draws the same rustc warning; already in `found.txt` from the runs of issue-1173, issue-4734, issue-5137 and issue-5263
Needs: none
Changelog: A list written or made inside a chain whose step pauses, as in `[1, 2].iter().map(fn(x) { slow(x) }).collect()`, is walked like one kept in a name instead of ending in an internal compiler error (NK1343).
Issue: broke I7, the cause was only given as "the defect of #5502", with no file or function, and the text of #5502 was not in the prompt
Owner: none
Comment: #5502, its probe as recorded in `found.txt` (issue-5137) prints `2` since the commit "A list made in a chain whose step pauses lives as long as its walk", and its `.filter(..).count()` form works too, so it can probably be closed; I did not see the issue's own text
Friction: three build cycles instead of one, because I found the chain-state and kept-step sites only after building the first fix; also `scripts/warnings.nika` run in the foreground on compiler files, which passed the 10 minute limit
Pushed: local e04536556aeb64ece92349dc0011e3f1c2a1850c
Commit: A list made in a chain whose step pauses lives as long as its walk
Files: tests/compiler/tests/known/a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk.nika tests/compiler/tests/known/a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk.stdin tests/compiler/tests/known/a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk.stdout tests/compiler/tests/known/a_pausing_step_over_a_list_literal_in_the_chain.nika tests/compiler/tests/known/a_pausing_step_over_a_list_literal_in_the_chain.stdout crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/project_tests.rs tests/compiler/tests/a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk.nika tests/compiler/tests/a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk.stdin tests/compiler/tests/a_list_made_in_a_pausing_chain_lives_as_long_as_its_walk.stdout tests/compiler/tests/a_pausing_step_over_a_list_literal_in_the_chain.nika tests/compiler/tests/a_pausing_step_over_a_list_literal_in_the_chain.stdout
Fixes: #5715

> A chain with a pausing step now works when its list is written or made inside the chain. The probe from "likely the same as #5502, reached by a shape that compiled before this commit" (#5715) prints `2` and `2` instead of ending in NK1343. The commit carries `Fixes #5715` and isn't pushed.
> 
> **Cause:** the compiler stored the loop's cursor in a `let`, so a list made in the chain was dropped before the first item was read. The code is in `emit_core_calls.nika` and `emit_stmt.nika`. The cursor is now held by a `match`, as the non-pausing list loop already does (ADR-chain-loop-v2 D6).
> 
> **What works now:** I fixed all the places with this fault, which goes further than the issue's probe:
> - lists returned by a call, or read from a field of a value made in the chain
> - `for` loops over such a chain
> - a `zip` with a list made in the chain
> - steps that pause and can fail
> - `io::lines().zip([1, 2].iter())`
> 
> **Checks:**
> - Both new tests failed before the fix with NK1343. I committed them first as known defects, and `nikaia test --known` then moved them into `tests/`.
> - 240 related test programs pass under both settings.
> - 77 related Rust tests, clippy and pre-push are green.
> 
> **For the supervisor:** "a pausing `map` over a list literal" (#5502) looks fixed by this too. Its text wasn't in my prompt, but the probe in `found.txt` that it was filed from now prints `2`. A similar probe from the run of issue #5263 (a kept function value as the step) now prints `3`. I left #5502 open.
> 
> **Still broken, not fixed here:**
> - **A chain kept in a name over a list made in it** ends in NK1343 even without a pause, and did before this change. I didn't check whether #4951 or #5578 already covers it:
>   ```
>   fn main() throws {
>     let s = [1, 2].iter().map(fn(y) { y + 1 })
>     for y in s { println(y) }
>   }
>   ```
> - **A false `warning: Unreachable call.`** appears on nearly every chain with a pausing step, including the issue's own probe. `found.txt` already lists it several times. The cause is the generated `Err(e) => Err(e)` arm for an error that can never occur; a small Rust program with the same arm gives the same warning.
