Result: done
Tests: both issue probes gave `NK1343` on the old compiler and give the expected `NK1102` now; `nikaia test --known` moved both known-defect tests into `tests/`; `nikaia test --both-settings` on 21 name filters around walks, kinds and reflected fields, all passed; `cargo test -p nikaia --test it -- reflection project describing field_defaults field_paths`, 109 passed; toml package 3 passed, 1 failed (`unknown_keys_are_skipped`, fails the same on the compiler before the change)
Gate: green
Deviation: `q.of()` and `q.of(v, v)` are refused too (`NK1101`), because the same check sees them and the second was silently accepted; a sentence was added to the `NK1102` row of the specification; the argument's type is not checked in a function that takes a `meta::Field`, because what its type parameters stand for is not known there
Found: `.of` on a field parameter: `fn read[T: Struct](f: meta::Field, v: T) throws { println(f.of(v)) }`, called as `read(q, v)` in a walk, gives `error[NK1343]: Internal compiler error.`
Found: a function that takes a field and walks another struct: `fn with_a_field[T: Struct](field: meta::Field, _value: T, other: In) throws { println(field.name) for q in T::fields { println(q.of(other)) } }`, called with a field of `Point` and `T` = `In`, gives `error[NK1343]: Internal compiler error.` with `Rustc output: cannot find function `with_a_field__Point__a` in this scope.`
Found: a walk over a generic struct: `struct Pair[A] { a: A, n: i64 }`, `fn show[T: Struct](v: T) throws { for q in T::fields { println(q.of(v)) } }`, `show(Pair { a: "x", n: 1 })` gives `error[NK1343]: Internal compiler error.` with `Rustc output: missing generics for struct `Pair`.`
Found: the argument of `variant.is(value)` is not checked: in `for q in T::variants`, `q.is(o)` with a value of another enum gives `error[NK1343]: Internal compiler error.` with rustc's `mismatched types`
Found: the toml package's test `unknown_keys_are_skipped` fails, also before this change: expected `expected `x >= 'a' && x <= 'z' || x >= 'A' && x <= 'Z' || …`, printed `expected `(x >= 'a' && x <= 'z') || (x >= 'A' && x <= 'Z') || …`
Needs: none
Changelog: Reading a walked field out of a value of another type, `q.of(other)`, is now refused with a message at the argument (`NK1102`), and `q.of` with no value or several with `NK1101`, instead of an internal compiler error or an ignored value.
Issue: complete
Owner: none
Comment: none
Friction: a second build, because the first version refused the `s` of a `Struct(s)` arm in a function that walks one parameter; and pre-push together with the commit dry run took over 10 minutes in the foreground
Pushed: local c08dd4e1df268ec7b58569ba77ae33e671d733d7
Commit: A walked field is read only out of its own struct (Fixes #5885)
Files: tests/compiler/tests/known/a_walked_field_is_read_out_of_its_own_struct.nika tests/compiler/tests/known/a_walked_field_is_read_out_of_its_own_struct.stderr tests/compiler/tests/known/an_inner_walks_field_is_read_out_of_the_inner_struct.nika tests/compiler/tests/known/an_inner_walks_field_is_read_out_of_the_inner_struct.stderr crates/nikaia-compiler/src/check_buildtime.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_buildtime.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_program.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_walked_field_is_read_out_of_every_value_of_its_struct.nika tests/compiler/tests/a_walked_field_is_read_out_of_every_value_of_its_struct.stdout tests/compiler/tests/a_walked_field_is_read_out_of_its_own_struct.nika tests/compiler/tests/a_walked_field_is_read_out_of_its_own_struct.stderr tests/compiler/tests/a_walked_field_takes_one_value_of_its_struct.nika tests/compiler/tests/a_walked_field_takes_one_value_of_its_struct.stderr tests/compiler/tests/an_inner_walks_field_is_read_out_of_the_inner_struct.nika tests/compiler/tests/an_inner_walks_field_is_read_out_of_the_inner_struct.stderr

> The missing check on the argument of `of` ("the argument of `of` is not checked against the walked struct", #5885) is fixed. The fix is committed locally as `c08dd4e1` (`Fixes #5885`), after `d7393469`, which holds only the known-defect tests. Nothing in the issue is left to build.
> 
> **What works now**
> - `q.of(o)` with a value of another struct is refused with `NK1102` at the argument: "`q.of` expects a value of type `Point`, but you're passing `Other`." Before, it ended in the internal error `NK1343`.
> - The outer value in an inner walk is refused the same way, and the help says to read the outer field first.
> - A number, `null`, a `T?` and a value of another type parameter are also refused with `NK1102`.
> - These still work and print what they did before:
>   - `T` itself, or the struct by its name
>   - `Shared[T]`, and list and map elements
>   - a second parameter of the same struct
>   - a `T?` after its `null` check
>   - the `s` of a `Struct(s)` arm
> 
> **How I checked it**
> - **Issue probes:** both gave `NK1343` on the old compiler. `nikaia test --known` moved their tests into `tests/`.
> - **New tests:** I added one for the accepted shapes, with its output recorded by the old compiler, and one for the refusals.
> - **Other checks:** the related compiler tests under both settings, 109 Rust reflection tests, clippy and pre-push are green.
> 
> **Built beyond the issue**
> - `q.of()` and `q.of(v, v)` are now refused with `NK1101`; the second used to compile and ignore the extra value.
> - I added a sentence to the `NK1102` row of the specification.
> - In a function that takes a `meta::Field`, the argument's type is not checked, because what its type parameters stand for isn't known there.
> 
> **Also broken, not touched** (all but the toml test end in `NK1343`)
> - **`.of` on a field parameter** fails even with the right value:
>   `fn read[T: Struct](f: meta::Field, v: T) throws { println(f.of(v)) }`
> - **A function that takes a field and also walks a struct** fails when it is called with the field of a different struct (`cannot find function with_a_field__Point__a`):
>   `fn with_a_field[T: Struct](field: meta::Field, _value: T, other: In) throws { for q in T::fields { println(q.of(other)) } }`
> - **Walking a generic struct** fails with "missing generics for struct `Pair`":
>   `struct Pair[A] { a: A, n: i64 }`, then `show(Pair { a: "x", n: 1 })` with `fn show[T: Struct](v: T) throws { for q in T::fields { println(q.of(v)) } }`
> - **`variant.is(o)`** with a value of another enum isn't checked either (a `for q in T::variants` walk calling `q.is(o)`).
> - **The toml package's test `unknown_keys_are_skipped`** fails on the old compiler too: its expected output lacks the parentheses now printed in `(x >= 'a' && x <= 'z') || …`.
> 
> Running tests here also rewrites the `toolchain` line of several `nikaia.lock` files, because this machine has rustc 1.100.1 and the files name 1.101.0. I put the four affected files back.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
