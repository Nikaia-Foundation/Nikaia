Result: done
Tests: `nikaia test --known --filter a_collect_in_an_arm`: 1 passed and moved into `tests/`; new refusal test `a_collect_in_an_arm_that_does_not_fit_is_refused` blessed with 8 errors, each read; `nikaia test --both-settings` with filters collect, arm, choice, optional, assigned, hash_set, returned: 389 passed, 0 failed; the pre-push expectations step: 1408 tests green; fails-before shown by running the probes on the old binary (NK1103, NK1104, NK1106)
Gate: green
Deviation: `collect_by_use` does not follow the arms itself; the place's type is noted on each arm's `collect()` before the walk (`collects_in_arms_wanted`) and used when that call is typed, because after the walk the arms have already met as `Vec` against `HashSet`; the test uses a `match` over a `T?` since Nikaia has no `if let`; a misfitting arm in a field is NK1106 and in an assignment NK1105, the codes those places already have; two indentation-only hunks of `nikaia fmt` in `check_core_stmt.nika` went into the commit
Found: an assignment does not ask its arms one by one, so `bag.seen = if bag.seen.len() > 1 { [1, 2] } else { collections::HashSet() }` with `seen: collections::HashSet[i64]` ends in "error[NK1343]: internal compiler error", "expected struct `HashSet<i64>` found struct `List<{integer}>`"
Found: `fn f(xs: ref Vec[i64?]) -> collections::HashSet[i64]? { return xs.iter().map(fn(x) { x }).collect() }` ends in "error[NK1343]: Internal compiler error.", "a value of type `std::option::Option<HashSet<i64>>` cannot be built from an iterator over elements of type `&std::option::Option<i64>`"
Found: `return if ask { xs.iter().map(fn(x) { slow(x) }).collect() } else { [] }`, where `slow` calls `time::sleep`, builds and runs but prints "warning: Unreachable call." at the arm, on the old binary too
Needs: none
Changelog: A `collect()` in an arm of an `if` or `match`, or at the end of a block, now builds the set, map or text that the `let`, field, assigned place or result declares.
Issue: wrong I<n>: the *To build* list names `if let`, which Nikaia does not have ("A condition can't bind a name"); I did not open docs/issues.md, so the rule's number is not given
Owner: none
Comment: none
Friction: running `nikaia fmt` on whole compiler files added five indentation-only hunks to `check_numbers2.nika`, which had to be taken out again and followed by another `lower-std`
Pushed: local 77d3040a1db5b120b3793f1dec80fc02b759e1ce
Commit: A `collect()` in an arm builds what the choice's place declares
Files: tests/compiler/tests/known/a_collect_in_an_arm_builds_what_the_place_declares.nika tests/compiler/tests/known/a_collect_in_an_arm_builds_what_the_place_declares.stdout crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_numbers2.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_numbers2.rs tests/compiler/tests/a_collect_in_an_arm_builds_what_the_place_declares.nika tests/compiler/tests/a_collect_in_an_arm_builds_what_the_place_declares.stdout tests/compiler/tests/a_collect_in_an_arm_that_does_not_fit_is_refused.nika tests/compiler/tests/a_collect_in_an_arm_that_does_not_fit_is_refused.stderr
Fixes: #4830

> `collect()` in an arm of an `if` or `match`, or at the end of a block, now builds what the place declares (#4830). It's finished and committed locally as "A `collect()` in an arm builds what the choice's place declares", with `Fixes #4830`. The known defect went in first as its own commit.
> 
> ## What works now
> - **Places:** the issue's probe prints `2` in all five: `let`, field, assignment, `return` and last expression. Nested choices and blocks work too.
> - **Types:** the test covers sets, maps, `String`, and `C[T]?` from both plain and `T?` items.
> - **Misfits:** an arm whose items don't fit is refused at that arm, even when every arm is wrong. The code is NK1104 for a result, NK1103 for a `let`, NK1106 for a field and NK1105 for an assignment.
> - **Assignments:** a misfit in an arm used to reach rustc as an internal compiler error (NK1343). It is now refused properly.
> - **Arguments:** an `if` passed as an argument still builds a `Vec`.
> 
> ## How I checked it
> - `nikaia test --known` moved the known defect into `tests/`. A second new test pins the refusals.
> - 389 neighbouring tests pass under both settings.
> - Pre-push is green, including its 1408 expectation tests. Clippy is clean and the unproved count did not rise.
> 
> ## Built differently from the issue
> - `collect_by_use` does not follow the arms itself. After the walk the arms have already been compared as `Vec` against `HashSet`, so the place's type is now noted on each arm's `collect()` before the walk.
> - Nikaia has no `if let`, so the test uses a `match` over a `T?` instead.
> 
> ## Other things I saw broken, not touched
> 1. **Assignment with a list arm that doesn't fit:** this still ends in NK1343, because an assignment doesn't check its arms one by one:
>    ```nika
>    bag.seen = if bag.seen.len() > 1 { [1, 2] } else { collections::HashSet() }
>    ```
> 2. **Collecting `i64?` items unchanged into a set:** NK1343, with no `if` involved:
>    ```nika
>    fn f(xs: ref Vec[i64?]) -> collections::HashSet[i64]? {
>      return xs.iter().map(fn(x) { x }).collect()
>    }
>    ```
> 3. **False warning "Unreachable call":** it appears on a pausing chain in an arm, also with a plain list and also on the old compiler. Here `slow` calls `time::sleep`:
>    ```nika
>    return if ask { xs.iter().map(fn(x) { slow(x) }).collect() } else { [] }
>    ```
