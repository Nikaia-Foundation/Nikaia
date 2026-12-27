Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_numbers4.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_numbers4.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/open_list_in_a_generic_field.nika tests/compiler/tests/open_list_in_a_generic_field.stdout
Commit: A generic struct's field holding a number list is typed by its uses
Body: `struct W[T] { x: T }` with `let w = W { x: [5, 6] }; println(f"{w.x[1]}")` gave NK1245 on develop (7bc51a664) and prints 6 now, by ADR-285 D1. Traced cause: `open_list_of` (check_numbers4.nika) knew only a name, an index and a lock's `get()`, and the `let` (check_core_stmt.nika) recorded open elements only for list and hull values. New `check_core_stmt_open_fields` gives each literal field declared as a type parameter and left a list of unknown elements (or a list of such lists) an open number, keyed by the list's node and written on its literals (`open_literal_lists`). Fields of one parameter share one number. The numbers go in the new `flow.open_fields`, which `open_list_of` reads for `w.x`; a `let row = w.x` and a `for e in w.x` hand the number on too.
Fixes: #2966
Pushed: local 9a8b9f765a6a9f37a8d562df8362bf5c40a04722
Tests: new tests/compiler/tests/open_list_in_a_generic_field (index, typed let u8, for walk, list of lists, two parameters, two fields of one parameter) green --both-settings, and on $NIKAIA_OLD (7bc51a664) it failed with 4x NK1245; a_hull_of_an_open_number_is_typed_by_its_read, a_list_of_number_lists_has_one_open_number, a_loop_over_an_untyped_number_list_copies, hull_of_open_numbers, a_number_list_literal_summed_is_typed green; lower-std fixpoint reached on the second build; clippy -p nikaia-std --features compiler -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Generic struct fields holding a number list: `W { x: [5, 6] }` of `struct W[T] { x: T }` now types the list by its uses (`w.x[1]`, `let s: u8 = w.x[0]`, `for e in w.x`) instead of refusing NK1245 (ADR-285 D1).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 6.4G free, no new entry over 100 MB)
Reviewed: 23a14af5bdb9c9144eb47f3cdf69a56e112116897a79f146c6e8568e4cd9a943
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
