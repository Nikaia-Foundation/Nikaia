Result: done
Tests: the issue's probe prints `p`; `a_fields_default_falls_back_to_text_or_a_bool` and `a_fields_default_is_a_value_of_its_own` fail on the old compiler and pass now with `--both-settings`; the 139 filtered reflection tests plus the moved test's filter gave 140 passed, 0 failed (run before the second test was added, compiler sources unchanged since); full suite not run
Gate: green
Deviation: `q.of(v) ?? "z"` and `q.of(v) ?? return` were fixed in the same commit, because typing the `??` turned their false `NK1245` into an `NK1343`; the known defect's hand-written `.stdout` was corrected, because it listed the parameters of `find(word; order, by)` in the wrong order; the known-defect commit 645aa2d9 lacks the attribution lines
Found: `q.of(v)` of an owned text field moves out of a `ref T`: `let d = q.of(v); println(d ?? "z")` on a `String?` field gives `error[NK1343]`, "cannot move out of `v.b` which is behind a shared reference"
Found: `q.of(v)` as the fallback moves too: `println(q.default ?? q.of(v))` gives `error[NK1343]`, "cannot move out of `v.a` which is behind a shared reference"
Found: a default handed to a `String?` parameter is refused, before the fix too: `keep(l, q.default)` with `fn keep(mut l: Vec[String?], s: String?)` gives `error[NK1342]: The compiler can't tell what type `q.default` is, so it can't put it into a `String?`.`
Found: a lambda around a default has no type: `let g = fn() { q.default ?? "z" }` then `println(g())` gives `error[NK1245]: The compiler can't tell what type `g()` is.`
Found: a `match` that hands on text made in its subject, before the fix too: `println(match mk(3) { null => "none", d => d })` with `fn mk(n: i64) -> String?` gives `error[NK1343]`, "`d` does not live long enough"
Found: three known defects pass but `nikaia test --known` cannot move them, "exists already" in `tests/`: `a_bound_of_a_result_is_found_through_a_recursion`, `a_lambda_hands_its_mut_text_parameter_on`, `a_lambda_in_a_function_field_assigns_to_its_mut_number`
Needs: none
Changelog: `field.default ?? "text"` and `field.default ?? false` now work in a loop over `T::fields`, and `field.of(value) ?? …` lends the field instead of failing to build.
Issue: complete
Owner: none
Comment: none
Friction: the first build fixed only the `NK1245` and showed the text-kind defect behind it, and `q.of(v)` needed a third build, because the shapes were not tried with one owned and one borrowed text field from the start
Pushed: local 2ecb9d95ce2753139d0b2bcfb20a2d02fbd300d7
Commit: A field's default with a text or bool fallback is typed in each turn (Fixes #5883)
Files: tests/compiler/tests/known/a_fields_default_falls_back_to_text_or_a_bool.nika tests/compiler/tests/known/a_fields_default_falls_back_to_text_or_a_bool.stdout crates/nikaia-compiler/src/check_arith.nika crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs tests/compiler/tests/a_fields_default_falls_back_to_text_or_a_bool.nika tests/compiler/tests/a_fields_default_falls_back_to_text_or_a_bool.stdout tests/compiler/tests/a_fields_default_is_a_value_of_its_own.nika tests/compiler/tests/a_fields_default_is_a_value_of_its_own.stdout

> "A field default with a text or bool fallback is not typed" (#5883) is fixed and committed locally as `2ecb9d95`. The issue's probe now prints `p`, and `nikaia test --known` moved its known defect into `tests/`.
> 
> **What was wrong**
> - **The error itself:** ADR-331 D5 and Part II say `field.default` is a `T?`, checked once per field. In the check of the body as written it has no type yet. It was let through without being counted as unknown, so the `??` around it was refused with `NK1245`.
> - **A second defect behind it:** the default took its text kind from the field, which can be borrowed text for one field and owned for the next. One shared `"z"` then came out in the wrong form (`NK1343`). A default is now always one `T?` with text of its own, and reading it twice in one turn is allowed.
> 
> **How I checked it**
> - The known-defect test and a new one, `a_fields_default_is_a_value_of_its_own`, fail on the old compiler and pass now under both settings.
> - 139 existing reflection tests, clippy and pre-push (including the 1378 expectation tests) are green.
> 
> **Different from the issue**
> - `q.of(v) ?? "z"` and `q.of(v) ?? return` had the same `??` problem, so I fixed them in the same commit. They now lend the field as `v.a ?? "z"` does.
> - I corrected the known defect's hand-written `.stdout`: it listed a function's parameters in the wrong order.
> 
> **Still broken, not fixed**
> 
> In these, `q` is a field from `T::fields` and `v` a `ref T`.
> - **`q.of(v)` of an owned text field moves out of `v`** (`NK1343`):
>   - `let d = q.of(v)` on a `String?` field
>   - `println(q.default ?? q.of(v))`
> - **A default handed to a `String?` parameter is refused** (`NK1342`, same before the fix): `fn keep(mut l: Vec[String?], s: String?)` called as `keep(l, q.default)`.
> - **A lambda around a default has no type** (`NK1245`): `let g = fn() { q.default ?? "z" }`, then `println(g())`.
> - **A `match` that hands on text made in its subject**, no reflection involved (`NK1343`, "`d` does not live long enough"; same before the fix): `println(match mk(3) { null => "none", d => d })` with `fn mk(n: i64) -> String?`.
> - **Three programs in `tests/known/` pass but can't be moved**, because `tests/` already has files of those names:
>   - `a_bound_of_a_result_is_found_through_a_recursion`
>   - `a_lambda_hands_its_mut_text_parameter_on`
>   - `a_lambda_in_a_function_field_assigns_to_its_mut_number`
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
