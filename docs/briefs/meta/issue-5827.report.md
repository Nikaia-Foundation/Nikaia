Result: done
Tests: `nikaia test --project tests/compiler --filter three_nested_field_walks_need_a_struct_at_each_level` passes on `target/fast/nikaia`, also with `--both-settings` (1 passed), and fails on the kept binary 4dd836d5bc8f from before 0145ecee4e (NK1343, "expected `{`, found `::`"); the issue's probe, with `[T: Struct]`, gives NK1180 today; no other tests were run
Gate: green
Deviation: no known defect was committed under `tests/known/`, because the probe already passed on `develop`; a test in `tests/compiler/tests/` pins it instead and its commit names the fixing commit 0145ecee4e, as the issue allows
Found: after a correct NK1180 on a middle walk, the walk inside it also gets a misleading NK1181; `struct Deep { z: i64 }`, `struct In { b: Deep }`, `struct Out { one: In, x: i64 }`, `fn show[T: Struct](_value: T) throws { for p in T::fields { for q in p.ty::fields { for r in q.ty::fields { println(r.name) } } } }`, `show(Out { one: In { b: Deep { z: 1 } }, x: 2 })` gives NK1180 at the field `x` and then "error[NK1181]: `.ty::fields` is written under `.ty`, but `.ty` is a value, not a type."; cause not traced
Found: a function taking a `meta::Field` is refused for a field it is never called with, possibly by design of `check_core_field_copies`; `struct Deep { z: i64 }`, `struct In { b: Deep, n: i64 }`, `struct Out { one: In }`, `fn inner(p: meta::Field) throws { for q in p.ty::fields { println(q.name) } }`, `fn show[T: Struct](_value: T) throws { for p in T::fields { inner(p) } }`, `show(Out { one: In { b: Deep { z: 1 }, n: 2 } })` gives "error[NK1180]: A field's `.ty` has no `::fields`." with "This happened while going through `T::fields` for `Deep`, at the field `z`."
Needs: none
Changelog: none
Issue: broke I5, the Found's probe leaves out the function around the loops and its `[T: Struct]` bound; without the bound it stops at NK1171 and NK1181 instead of the defect
Owner: none
Comment: none
Friction: none
Pushed: local 20e39af03477cab1abb4e51ac2d6b805d72288fa
Commit: Tests: three nested walks over a field's own type need a struct at each level (Fixes #5827)
Files: tests/compiler/tests/three_nested_field_walks_need_a_struct_at_each_level.nika tests/compiler/tests/three_nested_field_walks_need_a_struct_at_each_level.stderr

> The defect in "three nested walks without a match end in an internal compiler error" (#5827) was already fixed on `develop`. I only added a test that pins it, in 20e39af034 (`Fixes #5827`, not pushed). No compiler code changed.
> 
> **What fixed it:** "A loop inside a walk stands at its own field" (0145ecee4e, the fix for #5826). Each inner loop is now checked at its own struct's fields.
> 
> **How I checked it:**
> - **Today's compiler:** the probe gives NK1180 at `for r in q.ty::fields`. It names field `one` of `Out` and field `n` of `In`.
> - **A kept binary from before that fix (4dd836d5bc):** the same probe gives the NK1343 from the issue, "expected `{`, found `::`".
> - **Neighbouring shapes:** four walks, a method, a type passed as an argument and a call through another generic function are all refused with NK1180. Where every level is a struct, the walk still runs.
> 
> **The test:** `three_nested_field_walks_need_a_struct_at_each_level` covers three and four walks. It fails on the older binary and passes on today's with `--both-settings`. I didn't go through `tests/known/`, because there was no longer a defect to record there.
> 
> **Two other things I saw, neither fixed nor traced.** Both behave the same on the older binary.
> 
> 1. **A second, misleading error follows a correct refusal.** When the middle walk is refused, the walk inside it also gets NK1181, "`.ty` is a value, not a type". Only the NK1180 for field `x` belongs there:
>    ```nika
>    struct Deep { z: i64 }
>    struct In { b: Deep }
>    struct Out { one: In, x: i64 }
>    fn show[T: Struct](_value: T) throws {
>      for p in T::fields { for q in p.ty::fields { for r in q.ty::fields { println(r.name) } } }
>    }
>    fn main() throws { show(Out { one: In { b: Deep { z: 1 } }, x: 2 }) }
>    ```
> 
> 2. **A function taking a `meta::Field` is refused for a field it is never called with.** `inner` is only called with `one`, which is a struct, yet it gets NK1180 "for `Deep`, at the field `z`". `check_core_field_copies` makes a copy for the fields of every nested struct on purpose, so this may be intended, but the program looks valid to me:
>    ```nika
>    struct Deep { z: i64 }
>    struct In { b: Deep, n: i64 }
>    struct Out { one: In }
>    fn inner(p: meta::Field) throws {
>      for q in p.ty::fields { println(q.name) }
>    }
>    fn show[T: Struct](_value: T) throws { for p in T::fields { inner(p) } }
>    fn main() throws { show(Out { one: In { b: Deep { z: 1 }, n: 2 } }) }
>    ```
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
