Result: done
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia/tests/it/stored_views.rs tests/compiler/tests/a_struct_of_views_put_into_a_place_or_a_field_views_its_parameter.nika tests/compiler/tests/a_struct_of_views_put_into_a_place_or_a_field_views_its_parameter.stdout
Commit: A struct of views put into a caller's list, or nested in the literal handed back, points into the parameters it views
Body: Beside #5500's shape, the same false NK2302: a struct of views pushed by its name into a `mut` parameter's list, or nested in a literal pushed, set or handed back. ADR-tether-v1 D27 and ADR-views-v5 D8 accept them; the walk in `views.nika` now holds a nested literal with the one around it (`descend_held`) and counts such a push as no other use of the name. The pin in `stored_views.rs` that refused `l.push(h)` named no decision and now expects it accepted; handing `h` to a function that keeps it stays refused. The issue's own shapes are fixed in 6dddf0c5, its Rust pins in af468038; probe 2 already passed since 56a079a87b (#5433).
Fixes: #5500
Deviation: none
Needs: none
Changelog: A struct of views may be handed back through a second name, a branch or a field of another struct, or put into a caller's list by its name; it was refused with NK2302
Gate: green
Tests: `it` stored_views/text_views/tethers/views_kept/result_source 108 passed; `nikaia test --both-settings` filters struct_of_views, local_struct, handed_back, keeps_, kept, view_, place green; pre-push green (1276 expectations); clippy, unproved (overflow 950 to 949), lower-std fixpoint clean. Both accepting tests were refused with NK2302 on the compiler before their fix; `a_struct_of_views_stored_through_a_second_name_is_still_kept` pins the refusals that stay and was refused before too.
Found: A struct of views bound inside a tuple and taken back out of it is refused with NK2302 though ADR-views-v5 D8 says its result points into the parameters that reach it. Probe, `nikaia run F.nika`: `struct Pair {\n\ta: ref Vec[i64],\n\tb: ref Vec[i64],\n}\nfn f(x: ref Vec[i64], y: ref Vec[i64]) -> Pair {\n\tlet out = Pair { a: x, b: y }\n\tlet pair = (out, 1)\n\treturn pair.0\n}\nfn main() throws {\n\tprintln(f([1], [2, 3]).b.len())\n}` gives "`f` keeps `x` after this call" and the same for `y`; it should print `2`. Cause traced: `whole_handed_back` in `crates/nikaia-compiler/src/views.nika` follows a name into another name, a tail or a struct literal's field, not into a tuple's part, so it answers -1.
Issue: wrong I5: probe 2 already printed `2` on the lane's HEAD (56a079a87b, #5433); wrong I7: the `Destination` is noted at the literal's own `let`, because the check of the name's later uses knew only a `return` in the same block, not at the literal it moves into
Friction: `nikaia test --known` listed a_lambda_hands_its_mut_text_parameter_on as ok, and it lies in both `tests/known/` and `tests/`: a merge brought the known copy back
Disk freed: none; 1.1G test cache, 9.1G free; new entries over 100 MB: 436	target/nikaia-project-tests/rlib/4f5e82b28037485cc491ed169bc25cca188f24b803d0a186bcfb1230c4fffdd5;
Reviewed: 276de2ad58337e419bb8cc5f95221d98be97946368221885fd29ad6e8bc62cdb
Pushed: local f2c526cefa8ca0229505be1b328859fb704800de
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
