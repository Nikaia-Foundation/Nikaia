Result: done
Gate: green
Tests: new tests/compiler/tests/a_got_tuple_of_copies_handed_back_is_a_copy.nika (.stdout `3 2 0 true 7 x 2 1 9`; an arm over `pairs.get(0)` at `return`, as last value, beside a `(0, 0)` arm, compared with `==`, a nested `((i64, bool), scalar)`, `let s = pairs.last() ?? return null` then `return s`, `let s = pairs.get(0)` then `return s`, an arm over a BTreeMap's `get`), --both-settings ok; on the pre-fix binary (ac990ab1f) the same shapes drew NK1104 (arms), NK1131 (`last() ?? return`) and NK1343 (the `==` arm: can't compare `&(i64, i64)`), run as scratch probes before the change, no unstashed run (shared checkout); --filter tuple 106 ok, copy 44 ok, view 408 ok, match 96 ok, return 83 ok, get 54 ok, last 23 ok, first 26 ok, element 135 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (second build no change); cargo fmt, clippy -D warnings clean
Deviation: the copy is made at the read (`.copied()` on a list's `get`/`first`/`last`, as for a number, copied_walks) rather than as `*e` at the arm, so every use of the read is one value (arm, `let`, `??`); and `copies_plainly` is left as it is: `CheckState::copied` gains the tuple case (a_tuple_of_copies), since copies_plainly's other callers (closure params, needless-clone, async readers, copied_in_place) would change unrelated lowering
Found: none
Needs: none
Changelog: A tuple of copies read by a borrowed list's `get`, `first` or `last` (or a map's `get`) is a copy: handed back from a match arm, bound by a `let` past a jump or compared, it is copied out, no longer refused with NK1104/NK1131 or failing in rustc
Issue: fits I1-I13; I7 confirmed: does_not_copy answered true for a tuple of i64 (copied had no tuple case) and the arm bound the `&T` of `Option<&T>` uncopied
Friction: none
Body: CheckState::copied (check_values.nika) now answers true for a tuple, with no view part, whose parts all copy (a_tuple_of_copies, ADR-294 D9.1). check_core_method: a Vec get/first/last of such a tuple joins copied_walks (`.copied()` at the read) instead of lent_list_reads. check_core_flow_arm: a subject the get copies is not `listed`, so its arm binds the value and no part is copied again. check_core_stmt_let: the map-read tuple copy (#1535) skips a read copied_walks already copies (was `.copied().copied()`). A tuple with a String part stays NK1104/NK1131 (a_borrowed_tuple_as_the_last_value_is_refused still passes). No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_values.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_values.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/a_got_tuple_of_copies_handed_back_is_a_copy.nika tests/compiler/tests/a_got_tuple_of_copies_handed_back_is_a_copy.stdout
Commit: A tuple of copies read by a borrowed list's get is a copy, handed back from a match arm
Fixes: #3982
Reviewed: fb0fe5d3e36cbabe7e59c678386f6e50c07b63bfd3701b21f46c5e1d2929a527
Pushed: local ef34b9b43d5252b27acb7128ca7f49c623c84e98
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
