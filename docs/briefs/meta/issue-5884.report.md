Result: done
Tests: the issue's probe prints `1` and `x`; new tests `a_print_in_a_walk_writes_each_field_as_its_own_type` and `a_let_over_a_walked_field_is_a_view_of_it` failed on the old compiler and pass now with `--both-settings`; filters walk (176), fields (55), print (35), path (67), format (15), reflect (7), let_over (17) all passed, 0 failed, 11 of the fields, path and let_over results taken from their last run; full suite not run
Gate: green
Deviation: the fix commit bfe94d9b (`Fixes #5884`) lacks the two moved tests, because my file list missed renamed files; 37ab804b adds them, so the two must land together; `nikaia fmt`'s re-wraps of lines I did not write were left out of the commit; the pre-push checks were not run again for 37ab804b, which only adds the tests they had already covered
Found: a walk inside a walk over the same type, `for q in T::fields { for p in T::fields { println(q.of(value)) } }` over an `i64` and a `String` field, gives "error[NK1343]: Internal compiler error." with "Rustc output: the trait bound `i64: AsRef<str>` is not satisfied."
Found: `let mut v = q.of(value)` over a `String` field, and a later `v = q.of(value)`, give "error[NK1343]: Internal compiler error." with "Rustc output: cannot move out of `value.a` which is behind a shared reference."; the hand-written `let mut v = value.a` over a `ref` parameter is refused with NK2106
Found: `fn show[S](v: S) throws { println(f"{v}") }`, called with an `i64` and a `String` field, gives "error[NK1343]: Internal compiler error." with "Rustc output: `S` doesn't implement `std::fmt::Display`."
Found: `nikaia fmt` breaks `} else if (name == "first" || name == "last") && args.len() == 0 && facts.gets.contains(on_node) {` inside the brackets, after `(name == "first"`, and indents the branch two levels too deep; in `emit_core_calls.nika` it split `name == "last"` itself over two lines
Needs: none
Changelog: In a walk over a type's fields, `println(q.of(value))` and `let v = q.of(value)` now work when the fields have different types, where they stopped with an internal compiler error (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: file lists built with `awk '{print $2}'` from `git status --short` after staging, which gave only the old names of the moved tests and cost a second commit
Pushed: local 37ab804b7db494798d8a46aae8c76ad0ba8e4021
Commit: The tests of a print and a `let` in a walk over the fields, out of known/ (#5884)
Files: tests/compiler/tests/known/a_let_over_a_walked_field_is_a_view_of_it.nika tests/compiler/tests/known/a_let_over_a_walked_field_is_a_view_of_it.stdout tests/compiler/tests/known/a_print_in_a_walk_writes_each_field_as_its_own_type.nika tests/compiler/tests/known/a_print_in_a_walk_writes_each_field_as_its_own_type.stdout crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_leaves.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs tests/compiler/tests/a_let_over_a_walked_field_is_a_view_of_it.nika tests/compiler/tests/a_let_over_a_walked_field_is_a_view_of_it.stdout tests/compiler/tests/a_print_in_a_walk_writes_each_field_as_its_own_type.nika tests/compiler/tests/a_print_in_a_walk_writes_each_field_as_its_own_type.stdout

> The defect "a `let` over `q.of(value)` printed in a walk over an `i64` and a `String` field gives NK1343" (#5884) is fixed. The issue's probe now prints `1` and `x`. The work is committed locally and not pushed.
> 
> **What was wrong**
> - **Prints and f-strings:** the checker walks the body of `for q in T::fields` once per field. It recorded "this print is text, `Bytes` or a file's name" and "these f-string holes are names or all text" only once for all fields. One field's answer was therefore used for every field. These answers are now kept per field.
> - **`let v = q.of(value)`:** over a text, list or struct field this moved the field out of a value the function only borrows, which is also NK1343. It is now a view of the field, as `let v = value.name` is. A number is still copied.
> 
> **How I checked it**
> - There are two new tests, `a_print_in_a_walk_writes_each_field_as_its_own_type` and `a_let_over_a_walked_field_is_a_view_of_it`. Both failed on the old compiler and pass now under both settings.
> - The existing tests matching `walk`, `fields`, `print`, `path`, `format`, `reflect` and `let_over` pass under both settings. Clippy and the pre-push checks are green, and I did not run the full suite.
> 
> **Commits**
> - `a4ac4bc3` adds the known defects.
> - `bfe94d9b` is the fix, with `Fixes #5884`.
> - `37ab804b` adds the two tests in `tests/`. My file list missed them in the fix commit, so land the last two together.
> 
> All compiler changes are in Nikaia; the `.rs` changes are lowering output.
> 
> **Now refused instead of crashing:** `let v = q.of(value)` followed by `out.push(v)` gives NK1102 with the `.clone()` help. Written by hand over a by-value parameter, `let v = value.a` and `out.push(v)` compiles, because the field is moved. `out.push(q.of(value))` without the `let` works too.
> 
> **Still broken, not fixed here**
> 
> 1. A walk inside a walk over the same type still gives NK1343 on an `i64` and a `String` field. The per-field answers know only the innermost walk, and `turn_calls` and `turn_errors` are named the same way, so they probably share the limit.
>    ```
>    for q in T::fields {
>        for p in T::fields { println(q.of(value)) }
>    }
>    ```
> 2. `let mut v = q.of(value)` over a `String` field gives NK1343, "cannot move out of `value.a`". Assigning `v = q.of(value)` later does the same. The hand-written `let mut v = value.a` over a `ref` parameter is properly refused with NK2106.
> 3. An unbounded type parameter in a hole passes the checker, and then Rust refuses it with NK1343, "`S` doesn't implement `Display`". I called it with an `i64` and a `String`:
>    ```
>    fn show[S](v: S) throws { println(f"{v}") }
>    ```
> 4. `nikaia fmt` breaks a long `else if` in the middle of its brackets and indents the branch too deep. In `emit_core_calls.nika` it even split `name == "last"` over two lines. I left its unrelated re-wraps out of the commit.
>    ```
>    } else if (name == "first"
>            || name == "last") && args.len() == 0 && facts.gets.contains(on_node) {
>                written = "b"
>            }
>    ```
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
