1. **What cost the most:** tracing the NK1106 refusal. The cause the issue suspected, `Ty::fits` / `fits_through_deref`, was not the real one. The real decision is in `check_core_places_a_declared_field`: it turns a field value into a view only for a non-nullable target (`plain`), and `check_core_places_lent_field` only for a non-nullable given value. After that came the two build cycles, the second one only because `nikaia fmt` re-laid unrelated `if` heads and I had to rebuild my hunk by hand.
2. **What I looked up:** the facts that decide a field literal (`lent_fields`, `nullable_fields`), how arguments are opened (`emit_arg_opening_plain`), and how `Bytes` is built from text (`Bytes(s.bytes().collect())`; `s.as_bytes()` does not exist and `.bytes()` is an iterator).
3. **Checks:** the old-binary probes (8 shapes), the new test in both settings, the `field` filter (302 programs), pre-push, and the `$NIKAIA_OLD` runs of the two red tests. Wasted: one Bytes probe with the wrong constructor, and the rebuild after reshaping the hunk.
4. **One change that would save the most:** builder.md could say "write new code in the file's current shape and run fmt on a scratch copy only, while #4100 is open". That saves a re-lower and rebuild.
5. **What the issue lacked:**
   - `wrong I7`: the cause is not `Ty::fits` but the `plain` guard and `check_core_places_lent_field` in `check_core_places.nika`; `fits` is never reached for this value.
   - `rules-gap`: the issue named no non-text shapes (`ref Bytes?`, `ref P?`, a local). They fail the same way and were fixed along with it.
   - `knowledge: Checker and views | a `ref T` field value is turned into a view in `check_core_places_a_declared_field`, and the emitter writes `&` from `lent_fields`.`
6. Traps the next builder will meet:
   - Fact: Core | `nikaia fmt` on a pre-#2976 file rewrites dozens of `if` heads; put your hunk into `git show HEAD:F` by script rather than staging around fmt's diff.
   - Fact: Checker and views | Text is turned into `Bytes` with `Bytes(s.bytes().collect())`; `s.as_bytes()` is NK1171, and `.bytes()` into a `Bytes?` field is an NK1343 rustc error.
   - Fact: Core | On 2026-12-20 (a101ffc4), `a_moving_field_taken_out_of_a_parameter_still_keeps_it` and `let_moved_read_again` were red on `develop` and turn pre-push's expectations step red for every compiler commit.
7. Fact: none
