Result: done
Files: crates/nikaia-compiler/src/check_overflow.nika crates/nikaia-compiler/src/check_refusals.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_overflow.rs crates/nikaia-compiler/src/lowered/check_refusals.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_list_of_maybes_is_not_compared_with_a_list_of_values.nika tests/compiler/tests/known/a_list_of_maybes_is_not_compared_with_a_list_of_values.stderr tests/compiler/tests/a_list_of_maybes_is_not_compared_with_a_list_of_values.nika tests/compiler/tests/a_list_of_maybes_is_not_compared_with_a_list_of_values.stderr tests/compiler/tests/a_list_of_maybes_is_compared_with_another.nika tests/compiler/tests/a_list_of_maybes_is_compared_with_another.stdout
Commit: A list, tuple or type argument of `T?` compared with one of `T` is refused
Body: `[a] == [1]` with `a: i64?` was accepted and then NK1343 (can't compare Option<i64> with an integer); expected NK1102, as `a == 1` gets (Part I 2.3; Part III, NK1102 for two sides that disagree). Traced cause: a_maybe_compared_with_a_value (check_refusals.nika) asked only the two whole types. It now asks their parts too, with check_overflow_widens_inside in both directions, which reads a list beside an array item by item. That covers `==`, `!=`, `<` and the other orders over lists, arrays, views of them, tuples, maps, generic structs and nested ones; `[a] == [null]`, `[1, null] == [a, null]` and `[a] == []` still compare.
Fixes: #5107
Tests: known defect failed with NK1343 on the before binary, green now
Gate: green
Changelog: a list of `T?` is not compared with a list of `T` | `[a] == [1]` with `a: i64?`, and the same inside a tuple, an array, a map or a generic struct, was an internal error (NK1343) and is refused with NK1102, as `a == 1` is.
Reviewed: a32b323a65a9794bc2a070a8e8df9b1af2ddfc34617b01f8713c7a88a64785eb
Pushed: local 4698f17f6962374f7ccc90bf61f0ba34aaf4aed7
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
