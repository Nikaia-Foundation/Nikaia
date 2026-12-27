Result: done
Tests: the issue's probe prints `4`; the moved test and four new ones pass with `--both-settings` and fail on the old compiler; reflection/comptime set 240 passed, 0 failed (`drive_check_turn` timed out once at 300 s under load, then passed alone and in the final run); packages toml 3, json 10, yaml 38, db 4 passed; full suite not run
Gate: green
Deviation: went beyond the probe: nested loops over the same `T::fields` or `f.params` get turns of their own, `match` arms a field's kind cannot take are skipped (ADR-type-kinds-v1 D4), and a `comptime` reading more than the name of two loops' fields is refused with a clear NK1127 (probed only, no test); the first two because the inner turns needed them to keep existing refusals right; the note of the third refusal in `the_fields_of_a_fields_type_that_is_no_struct_are_refused.stderr` changed; ADR-304 D8 got a bullet
Found: a field default with a text or bool fallback is not typed: `struct P { a: String = "p" }`, `for q in T::fields { println(q.default ?? "") }` gives "error[NK1245]: The compiler can't tell what type `q.default ?? ""` is."
Found: `for q in T::fields { let v = q.of(value)` then `println(v) }` over an `i64` and a `String` field gives "error[NK1343]: Internal compiler error." with "Rustc output: the trait bound `i64: AsRef<str>` is not satisfied."
Found: the argument of `of` is not checked against the walked struct: `fn show[T: Struct](_value: T, o: Other) throws { for q in T::fields { println(q.of(o)) } }` gives NK1343 "Rustc output: no field `a` on type `&Other`."; `println(q.of(value))` with the outer value in an inner walk now fails this way too, where the old compiler refused it with NK1201 for a wrong reason
Found: in a three-level walk with `struct Out { x: A, y: B }`, `A { c: C }`, `B { c: C, d: i64 }`, `count(p.of(value))` in the innermost loop gives NK1343 "Rustc output: mismatched types." "Expected reference `&B` found reference `&A`", on the old compiler too
Needs: none
Changelog: In a loop over the fields of a field's own type, `q.default` and `q.name` are the inner field's, and a message names both loops.
Issue: rules-gap, the bodies of #5802 and #5825 were not in the prompt; the work did not need them
Owner: none
Comment: none
Friction: waiting for `scripts/pre-push.nika`, whose `warnings` check took about 7 minutes and longer while other tests ran, and comparing old and new compilers through `scripts/probe.nika`, which always runs the new one
Pushed: local 0145ecee4e5df19ea85d3ee6ec96631f34eeabff
Commit: A loop inside a walk stands at its own field: `q.default` of an inner walk is the inner field's (Fixes #5826)
Files: tests/compiler/tests/known/an_inner_walks_default_is_of_the_inner_field.nika tests/compiler/tests/known/an_inner_walks_default_is_of_the_inner_field.stdout crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/adr/adr-304.md tests/compiler/tests/a_loop_over_the_same_fields_again_has_its_own_turns.nika tests/compiler/tests/a_loop_over_the_same_fields_again_has_its_own_turns.stdout tests/compiler/tests/an_inner_walk_of_a_functions_types_reads_its_own_field.nika tests/compiler/tests/an_inner_walk_of_a_functions_types_reads_its_own_field.stdout tests/compiler/tests/an_inner_walk_reads_its_own_field.nika tests/compiler/tests/an_inner_walk_reads_its_own_field.stdout tests/compiler/tests/an_inner_walks_default_is_of_the_inner_field.nika tests/compiler/tests/an_inner_walks_default_is_of_the_inner_field.stdout tests/compiler/tests/an_inner_walks_fallback_is_of_the_inner_field.nika tests/compiler/tests/an_inner_walks_fallback_is_of_the_inner_field.stderr tests/compiler/tests/the_fields_of_a_fields_type_that_is_no_struct_are_refused.stderr

> The inner-walk bug (#5826) is fixed and committed locally as `0145ecee` with `Fixes #5826`; nothing is pushed.
> 
> **What works now**
> - The issue's probe prints `4`: in a loop over the fields of a field's own type, `q.default` and `q.name` belong to the inner field.
> - **Cause:** the checker walked the body once per field of `T` and treated every loop variable as that one field. The emitter already had it right.
> - **Fix:** an inner loop is now checked once per field of its own type, to any depth. Error messages name both loops.
> - `q.of(p.of(value))` printed in an inner walk now works too; it was refused before.
> 
> **How I checked it**
> - The known defect moved into `tests/`, and I added four new tests. All five fail on the old compiler and pass on the new one under both settings.
> - The reflection and comptime tests pass (240), as do the toml, json, yaml and db package tests. `drive_check_turn` timed out once under load, then passed alone and in the final run.
> - Clippy, `pre-push` and `unproved --check` are clean. I did not run the full suite.
> 
> **Changes beyond the issue's text**
> - **Repeated loops:** a loop over `T::fields` or `f.params` inside another loop over the same list is now checked for every pair of fields. A wrong fallback there used to be an internal compiler error; now it is NK1103.
> - **Untaken arms:** an arm of a `match` on a field's kind is no longer checked at a field that can't take it (ADR-type-kinds-v1, D4).
> - **`comptime` over two loops:** a value that reads more than the name of both loops' fields is refused with a clear NK1127. Before, it was NK1127 with a "compiler's fault" build error. No test covers this one; I only probed it.
> - **Changed expected output:** `the_fields_of_a_fields_type_that_is_no_struct_are_refused.stderr` keeps its three refusals, but the third note now names both loops.
> - **ADR:** ADR-304 D8 has a new bullet describing this.
> - No Rust was written by hand.
> 
> **Other things I saw broken (not fixed)**
> 
> All of these also fail on the old compiler:
> 1. A default with a text or bool fallback can't be typed (NK1245). `?? 0` works.
>    ```
>    struct P { a: String = "p" }
>    for q in T::fields { println(q.default ?? "") }
>    ```
> 2. Keeping `q.of(value)` in a variable is an internal error (NK1343, `i64: AsRef<str>`) when the fields have different types, here an `i64` and a `String`.
>    ```
>    for q in T::fields {
>        let v = q.of(value)
>        println(v)
>    }
>    ```
> 3. The argument of `of` is never checked, so a value of the wrong struct reaches rustc (NK1343, `no field a on type &Other`).
>    ```
>    fn show[T: Struct](_value: T, o: Other) throws {
>        for q in T::fields { println(q.of(o)) }
>    }
>    ```
>    `println(q.of(value))` with the outer value in an inner walk now fails this way as well. The old compiler happened to refuse it with NK1201, for the wrong reason.
> 4. A three-level walk fails with NK1343 (expected `&B`, found `&A`) when two outer fields' types hold the same inner struct. The generated copy of the call seems to be told apart by the innermost field only.
>    ```
>    struct Out { x: A, y: B }     // A { c: C }, B { c: C, d: i64 }
>    // innermost loop, over the fields of C:
>    println(f"{count(p.of(value))}")     // fn count[V: Struct](_v: V) -> i64
>    ```
> 
> `scripts/probe.nika` always runs `target/fast/nikaia`, even when another compiler starts it. To compare two compilers, run each one directly on the file.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
