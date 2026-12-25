1. **Cost:** three `lower-std` + build cycles (the first took 13 minutes). The second added the kept `T?` parameter and the `.clone()` help; the third only fixed one note's wording and trimmed a test. One `push` probe before the second cycle was run on the old compiler only, so its gap showed up a cycle late.
2. **Looked up:** how a struct field is checked (`check_core_places_a_declared_field`), `expect_kept_asked`, `a_map_read_kept`, `check_widened_slot`, and the format of `tests/known/`.
3. **Checks:** 2,060-program old/new `check` sweep (run twice, useful), 1,357 filtered `tests/compiler` programs, 553 `it` tests, pre-push with 1,017 expectations, clippy. Partly wasted: running `nikaia fmt` on `check_core_places.nika`, which reformatted unrelated hunks and had to be undone, and one `nikaia run` on a file inside `tests/compiler`, which is refused.
4. **One change:** have `builder.md` ask for a sweep of neighbouring shapes (`T?`, `get(i)`, wrong type, kept parameter, `push`) before the first build, with each gap marked fix or `Found:`.
5. **Issue:** `complete`. The suspected cause was right, only narrower than the real gap.
   - `knowledge: Checker and views | A variant's arguments are checked in check_core_call_variant_parts, a struct literal's fields in check_core_places_a_declared_field, and a rule added to one usually belongs in the other.`
6. Traps:
   - `Fact: Core | nikaia fmt on check_core_places.nika still rewrites unrelated if heads (2026-12-24, #4100), so edit it without fmt or keep only your hunks.`
   - `Fact: Tests and the gate | nikaia run refuses a file under tests/compiler/tests, so copy it to the scratchpad to run it on $NIKAIA_OLD.`
7. Next builder:
   - `Fact: Checker and views | Std method arguments such as Vec::push are checked in check_core_call_on_given, apart from check_arguments, and a lent element pushed into a Vec[T?] is still NK1343 there (2026-12-24, 862e3cd4).`
   - `Fact: Checker and views | A false-refusal sweep copies each tests/compiler program to its own directory, runs check with $NIKAIA_OLD and target/fast/nikaia and compares the output; on 2026-12-24 (862e3cd4), 2,060 programs gave 2 differences, both intended.`
