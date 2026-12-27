Result: done
Tests: the issue's probe prints `3 1`; `nikaia test --both-settings --filter a_buffer_given_a_new_value` 1 passed, 0 failed, and the same test fails with NK1343 on the old binary; `nikaia test --known` moved only this issue's test into `tests/`; all 5,221 existing programs in `tests/compiler/tests` lower alike (same Rust or same refusal) with the old and new binary, compared but not run; about 45 scratch probes, where none that compiled before broke
Gate: green
Deviation: the fix covers text, maps, structs, comparisons and literal assignment as well as lists, because they share the cause or the kept name; the neighbouring tests were compared by their lowered output instead of run; `nikaia fmt` also rewrapped one unrelated line in `emit_core_flow.nika`
Found: a text passed to a call and then given a new value in a loop is refused by rustc: `let mut y = f"short{x}"; let r = longest(x, y); for i in 0..<3 { y = f"round {i}" }; println(f"{r} {y}")` gives `error[NK1343]: Internal compiler error.` with `Rustc output: borrow of moved value: `y`.`
Found: `lower-std` stores old output under new sources when a source is edited during its run, since `lower_std` in `crates/nikaia/src/sysroot.rs` calls `tools_inputs(&package, &paths)?` again after lowering to make its cache key; the next run printed `lower-std: /home/user/Nikaia/crates/nikaia-compiler/src: unchanged` although the sources were newer
Found: `nikaia test --known` reports three passing known defects as not moved: `a_bound_of_a_result_is_found_through_a_recursion: tests/a_bound_of_a_result_is_found_through_a_recursion.nika exists already`, and the same for `a_lambda_hands_its_mut_text_parameter_on` and `a_lambda_in_a_function_field_assigns_to_its_mut_number`
Found: a value that itself holds views, given a new value in a branch under a view, is still refused: `let mut held = line.split(" ").collect(); let read = held[0..]; if line.bytes.len() > 1 { held = line.split("b").collect() }; println(f"{read.len()} {held.len()}")` gives `error[NK1343]` with `Rustc output: cannot assign to `held` because it is borrowed.`
Needs: none (decided 2026-12-27, filed as #5877; asked: may the runtime's `Keep` get a put that hands out a changeable value (new Rust), so that `held = [1]; held.push(2)` in the branch works while `read` views the old value; today it is NK1343, as is handing the name over or returning it whole after the new value)
Changelog: A list, text, map or struct can be given a new value in an `if`, a loop or a `match` while a view of its old value is still read, as long as it is only read or given further new values afterwards.
Issue: the suspected cause was partly wrong, but I did not look up its number in docs/issues.md: the keep is lost for text, maps and structs too, because the keep planner asks `view_changes` without the checker's facts and the emitter dropped its own answer
Owner: none
Comment: #4096, its known defect still fails the same way after a6754f9c, `cannot assign to `dest` because it is borrowed`
Friction: I edited sources while `lower-std` was running, which left a wrong cache entry and cost one empty lowering and build round; a null-match mistake in my new helper cost another lowering
Pushed: local a6754f9ca18e14c110ed75f08723022c6f5b23ae
Commit: A buffer given a new value in a branch lives on under its view (Fixes #5725)
Files: tests/compiler/tests/known/a_buffer_given_a_new_value_in_a_branch_lives_on_under_its_view.nika tests/compiler/tests/known/a_buffer_given_a_new_value_in_a_branch_lives_on_under_its_view.stdout crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/emit_contracts.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/given_up.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/emit_contracts.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/given_up.rs crates/nikaia-compiler/src/nikaia.proofs scripts/self_hosting.py tests/compiler/tests/a_buffer_given_a_new_value_in_a_branch_lives_on_under_its_view.nika tests/compiler/tests/a_buffer_given_a_new_value_in_a_branch_lives_on_under_its_view.stdout
Supervisor: 2026-12-27: accepted, the wider types share the cause and are tested; the changeable keep is #5877

> The issue's probe now prints `3 1`, and the fix is committed locally as `a6754f9c` with `Fixes #5725`. `nikaia test --known` moved its known defect into `tests/`.
> 
> ## What works now
> - **New values under a view:** a name can get a new value in an `if`, a loop or a `match` while a view of its old value is still read. The view can be a slice, an element, a field, `.iter()`, `.keys()` or `.trim()`.
> - **Types covered:** lists, text, maps and structs that own their data. Text and structs failed as well, not only lists as the issue says.
> - **Using the name afterwards:** `==`, `!=` and the orderings on it work, and so does assigning a text literal to an owned text.
> 
> ## Cause
> The issue's guess was only partly right. The keep planner calls `view_changes` without the checker's facts, so it only saw views that a call hands back. The emitter does have those facts and found the case, but its answer was dropped. The new `given_up.nika` puts that answer into the keep plans. No Rust was written by hand.
> 
> ## How I checked it
> - The test fails on the old compiler and passes on the new one, in both settings.
> - All 5,221 existing compiler test programs lower to exactly the same Rust as before.
> - A second `lower-std` changes nothing. Clippy, `pre-push` and the unproved check are green.
> 
> ## What is left
> These were refused with NK1343 before and still are:
> - **Changed in place after the new value**, or handed over or returned whole:
>   ```
>   let mut held = [4, 5, 6]
>   let read = held[0..]
>   if xs.len() > 1 {
>       held = [1]
>       held.push(2)
>   }
>   println(f"{read.len()} {held.len()}")   // should print 3 2
>   ```
>   `Keep::put` only lends its value read-only. This needs a keep that hands out a changeable value, which means new Rust in the runtime, so **it needs a supervisor decision**.
> - **Values that hold views themselves**, such as `held = line.split("b").collect()`. A keep cannot hold those.
> 
> ## Also broken
> - **A text passed to a call, then given a new value in a loop**, fails with NK1343 "borrow of moved value: `y`". I did not look for the cause.
>   ```
>   fn longest(a: String, b: String) -> String {
>       if a.bytes.len() >= b.bytes.len() { return a }
>       return b
>   }
>   // in main, with x a text made earlier:
>   let mut y = f"short{x}"
>   let r = longest(x, y)
>   for i in 0..<3 { y = f"round {i}" }
>   println(f"{r} {y}")
>   ```
> - **`lower-std` can cache the wrong output.** In `crates/nikaia/src/sysroot.rs`, `lower_std` calls `tools_inputs` again after lowering to make its cache key. If a source is edited during the run, the old output is stored under the new sources, and the next run says "unchanged". That happened to me; setting `NIKAIA_LOWER_CACHE_SALT` got past it.
> - **Three known defects pass but cannot be moved**, because `tests/` already has a file of the same name: `a_bound_of_a_result_is_found_through_a_recursion`, `a_lambda_hands_its_mut_text_parameter_on` and `a_lambda_in_a_function_field_assigns_to_its_mut_number`.
