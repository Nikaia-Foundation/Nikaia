Result: done
Pushed: local ac990ab1fbe7348f489738080b1bccc0a4a504fc
Gate: green
Tests: new tests/compiler/tests/an_element_got_from_a_borrowed_list_handed_back_is_refused.nika (.stderr; an arm over `pairs.get(0)` of a struct at a `return` and as the last value, of a `Vec[i64]`, and over a map's `get`; all four gave NK1343 on the binary before this change (2f0bfbd7), now NK1104) and an_element_got_from_a_borrowed_list_copied_is_its_own.nika (.stdout `1 4 4 a 1`; `.clone()`, an i64 element at a `return` and as the last value, a field read out; passed before too), both --both-settings ok; the #3978 tests still ok; --filter tuple 105 ok, view 408 ok, match 96 ok, return 83 ok, get 54 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: the arm name of a `get` keeps its type `P` (To build 1 asked to type it as a view): the lowering already binds it `&P` through narrowing.got_refs (#1562), so the hand-back check asks that set (CheckState::a_lent_arm_part) instead; typing the name a view would change every read of it in the arm and its lowering
Found: none
Needs: none
Changelog: An element a borrowed list's or map's `get` reads, bound by a match arm and handed back whole (`match pairs.get(0) { null => return null, e => return e }`, or as the last value), is refused with NK1104, as the arm over `slots[0]` is, instead of an internal compiler error
Issue: fits I1-I13; I7 confirmed: `let d: bool = e` in the arm says `P`, not a view of a `P`
Friction: none
Body: check_core_a_got_value (check_core_leaves.nika): a name an arm bound out of a `std` `get` (narrowing.got_refs, the `&T` the lowering binds) whose type is no view, holds none and does not copy is lent; check_core_a_lent_tuple_handed_back (the `return` check) and the read record behind the last-value check (renamed flow.lent_value_reads, check_core_a_lent_value_last) ask it beside the lent tuple, so both draw the NK1104 a struct's view draws. A copy element (`ref Vec[i64]`) stays accepted. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs tests/compiler/tests/an_element_got_from_a_borrowed_list_handed_back_is_refused.nika tests/compiler/tests/an_element_got_from_a_borrowed_list_handed_back_is_refused.stderr tests/compiler/tests/an_element_got_from_a_borrowed_list_copied_is_its_own.nika tests/compiler/tests/an_element_got_from_a_borrowed_list_copied_is_its_own.stdout
Commit: An element a borrowed list's get reads, handed back from a match arm, is refused with NK1104, not an internal error
Fixes: #3979
Reviewed: be773f45c36490853f38d9aa7d5f1908da9bfbcce88744f14f6bb2f8cd23fecc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
