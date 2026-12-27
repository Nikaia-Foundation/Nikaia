Result: done
Tests: `nikaia test --both-settings` with the filters `the_fields_of reflect kind_ _kind function_result listed_function`: 72 passed, 0 failed; on the old compiler the two walk tests failed as wanted and the refusal test passed, since it pins unchanged behaviour; `nikaia test --known`: the committed known defect passed after the fix and was moved; `cargo test --test it -- specification::`: 5 passed, 0 failed
Gate: green
Deviation: none
Found: a walk over `q.ty::fields` inside `for q in s::fields` in a `Struct(s)` arm of `match p.ty::kind` is falsely refused at a non-struct field of the outer struct; `struct Deep { z: i64 }`, `struct In { b: Deep }`, `struct Out { one: In, x: i64 }`, `match p.ty::kind { Struct(s) => { for q in s::fields { for r in q.ty::fields { println(r.name) } } }, else => println("none"), }` under `for p in T::fields` gives "error[NK1180]: A field's `.ty` has no `::fields`." with "This happened while going through `T::fields` for `Out`, at the field `x`."
Found: `q.default` in an inner walk is typed as the outer field's type; `struct In { a: i64 = 4 }`, `struct Out { one: In }`, `Struct(s) => { for q in s::fields { let d = q.default ?? 0 println(d) } }` (a line break before `println`) under `for p in T::fields { match p.ty::kind { … } }` gives "error[NK1103]: The fallback of this `??` is a number, but the left side holds `In`." and "error[NK1201]: You can't print the struct `In`."
Found: three nested walks without a match end in an internal compiler error where NK1180 is due; `struct Deep { z: i64 }`, `struct In { b: Deep, n: i64 }`, `struct Out { one: In }`, `for p in T::fields { for q in p.ty::fields { for r in q.ty::fields { println(r.name) } } }` gives "error[NK1343]: Internal compiler error." with "Rustc output: expected `{`, found `::`."
Found: `nikaia test --known` lists `a_bound_of_a_result_is_found_through_a_recursion` and `a_lambda_hands_its_mut_text_parameter_on` as "passing, but not moved: … exists already"
Needs: none
Changelog: `p.ty::fields` is walked inside a `Struct(…)` arm of `match p.ty::kind`, whether the arm binds the type or not.
Issue: complete
Owner: none
Comment: none
Friction: `probe.nika --file` refuses paths outside the working directory, so the probes had to be copied from the scratchpad into `target/`
Pushed: local d8e8cdcd3713f0e0a868cb87317b20e33aa34e48
Commit: `p.ty::fields` is walked inside a `Struct(…)` arm of `match p.ty::kind`
Files: tests/compiler/tests/known/the_fields_of_a_fields_type_are_walked_in_a_struct_arm.nika tests/compiler/tests/known/the_fields_of_a_fields_type_are_walked_in_a_struct_arm.stdout crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs docs/specification/20-nikaia-advance.md docs/specification/adr/adr-type-kinds-v1.md tests/compiler/tests/the_fields_of_a_fields_type_are_walked_beside_other_walks.nika tests/compiler/tests/the_fields_of_a_fields_type_are_walked_beside_other_walks.stdout tests/compiler/tests/the_fields_of_a_fields_type_are_walked_in_a_struct_arm.nika tests/compiler/tests/the_fields_of_a_fields_type_are_walked_in_a_struct_arm.stdout tests/compiler/tests/the_fields_of_a_fields_type_that_is_no_struct_are_refused.nika tests/compiler/tests/the_fields_of_a_fields_type_that_is_no_struct_are_refused.stderr
Fixes: #5802

> `p.ty::fields` is now walked inside a `Struct(…)` arm of `match p.ty::kind`, whether or not the arm binds the type. The issue is finished and committed locally as `d8e8cdcd` with `Fixes #5802`; nothing is pushed.
> 
> **What was wrong:** the check refused `p.ty::fields` in every turn of the walk whose field is no struct, even inside a `Struct` arm that such a turn never takes. The refusal is now skipped inside that arm, for that binding only. NK1180 stays in other arms, after the match, and for another binding of the same name inside the arm.
> 
> **Also fixed by this:** parameters from `F::params`, the parameters and result of listed functions, and a `meta::Field` parameter use the same check, so they now work too.
> 
> I added the sentence to Part II and the rule to ADR-type-kinds-v1. The fix is in Nikaia, and the only Rust that changed is lowered output.
> 
> **How I checked it**
> - **Known defect:** the issue's probe was refused with NK1180 before the fix. I committed it first as a known-defect test (`537e5da5`), and it now passes as a normal test.
> - **New tests:** one covers the walk beside other kinds of walks, the other the cases that stay refused. Both walk tests fail on the old compiler. The refusal test passes on both, because it pins behaviour that did not change.
> - **Wider checks:** the related reflection tests passed under both settings (72 of 72), as did the specification tests, clippy and the pre-push checks.
> 
> **Still broken: walks nested inside another walk**
> 
> I saw three failures and re-ran them on the new compiler. From reading the code, the likely cause is that `check_core_turn_of` judges the inner loop's binding by the outer loop's turn. I did not trace it further. All three use this frame:
> 
> ```nika
> fn walk[T: Struct]() throws { for p in T::fields { … } }
> fn main() throws { walk[Out]() }
> ```
> 
> 1. A third level inside an arm is wrongly refused with NK1180 at the field `x`. The types are `Deep { z: i64 }`, `In { b: Deep }` and `Out { one: In, x: i64 }`:
>    ```nika
>    match p.ty::kind {
>        Struct(s) => { for q in s::fields { for r in q.ty::fields { println(r.name) } } },
>        else => println("none"),
>    }
>    ```
> 2. A default read in the inner walk gets the outer field's type, here `In`, which gives a false NK1103 and NK1201. The types are `In { a: i64 = 4 }` and `Out { one: In }`:
>    ```nika
>    match p.ty::kind {
>        Struct(s) => { for q in s::fields { let d = q.default ?? 0
>            println(d) } },
>        else => println("none"),
>    }
>    ```
> 3. Three levels without a match end in an internal compiler error, NK1343 ("expected `{`, found `::`"), where NK1180 is due for the `i64` field. The types are `Deep { z: i64 }`, `In { b: Deep, n: i64 }` and `Out { one: In }`:
>    ```nika
>    for q in p.ty::fields { for r in q.ty::fields { println(r.name) } }
>    ```
> 
> **Two leftover known-defect files:** `nikaia test --known` reports `a_bound_of_a_result_is_found_through_a_recursion` and `a_lambda_hands_its_mut_text_parameter_on` as passing but not moved, because a test of that name already exists. I left both alone.
