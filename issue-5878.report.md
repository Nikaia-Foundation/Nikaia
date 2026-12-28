Result: done
Tests: every tests/compiler program with a `.bounds` file or that runs `--bounds` or `lower-std`, both settings: 482 passed, 4 failed on expectations that only gained claims or proofs; those 4 re-recorded and, with the 3 new tests, 7 passed; with empty caches the new proved-case test fails on the old compiler and passes on the new one, the two "stays checked" tests pass on both; the one `packages/json` `.bounds` test passed; `scripts/unproved.nika --check` before and after is the same (compiler index 822, overflow 885, division 3; std 8, 52, 6; std runtime 6, 48, 1)
Gate: green
Deviation: `0 < marks.len()` is still asked beside the largest index, since replacing it would lose the proof of `marks[0]` where a caller proves no more; the short-list test hands a list of unknown length behind `!is_empty()`, since a provably too short one is refused with NK1207; at most four lists a function are asked and `Array` is left out, its length being in its type; `WALK_VERSION` raised 98.3 to 98.4 and the `packages/logic` proof book refreshed, both needed by the change but not named in the issue
Found: none
Needs: none
Changelog: A fixed index into a list parameter, such as `marks[1]`, needs no bounds check when every caller in the package proves the list long enough.
Issue: wrong I-number not determined (docs/issues.md not read): *To build* says the smaller indexes follow from the largest, which loses `marks[0]` where a caller proves only a non-empty list; and *Files* leaves out `bounds_proven.nika`, whose `WALK_VERSION` must rise, while `bounds_walk.nika` needed no change
Owner: none
Comment: #4012, fixed indexes into parameter lists now get derived claims; four reads in `packages/logic` (one in `sv_smtlib`, three in `sv_xor`) lost their check, and the unproved counts of the compiler and std did not move
Friction: `WALK_VERSION` was not raised before the first build, so the new compiler showed the old one's kept walks; that cost a diagnosis, a stopped measurement and a second build cycle
Pushed: local eb5da267c2594a2e8926ab5d4a673259ddbf6bd0
Commit: A fixed index into a parameter's list asks its callers for the length (Fixes #5878)
Files: crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smtlib.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_xor.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/adr/adr-prover-found-facts-v1.md packages/logic/nikaia.proofs tests/compiler/tests/a_callee_of_a_function_in_a_recursion_cycle_keeps_its_derived_precondition.bounds tests/compiler/tests/a_cut_is_as_long_as_its_ends_are_apart.bounds tests/compiler/tests/a_fixed_index_in_a_pub_function_gets_no_derived_claim.bounds tests/compiler/tests/a_fixed_index_in_a_pub_function_gets_no_derived_claim.nika tests/compiler/tests/a_fixed_index_in_a_pub_function_gets_no_derived_claim.stdout tests/compiler/tests/a_fixed_index_into_a_parameters_list_is_derived.bounds tests/compiler/tests/a_fixed_index_into_a_parameters_list_is_derived.nika tests/compiler/tests/a_fixed_index_into_a_parameters_list_is_derived.stdout tests/compiler/tests/a_fixed_index_one_call_hands_too_short_a_list_keeps_its_check.bounds tests/compiler/tests/a_fixed_index_one_call_hands_too_short_a_list_keeps_its_check.nika tests/compiler/tests/a_fixed_index_one_call_hands_too_short_a_list_keeps_its_check.stdout tests/compiler/tests/a_split_collected_is_one_piece_at_least.bounds tests/compiler/tests/bounds_a_push_into_an_inner_list_keeps_every_inner_length_as_a_floor.bounds

> "A fixed index into a parameter's list, `marks[1]`, stays checked" (#5878) is fixed and committed locally as `eb5da267` (`Fixes #5878`), not pushed.
> 
> **What works now**
> - `nikaia check --bounds` lists `marks[1]` of the issue's probe as proved, with `derived first: 1 < marks.len(), proved at the calls on lines 7`.
> - It also works for a list in a field of a parameter (`row.ks[1]`), and through a function that only hands its list on.
> - The rule is written into ADR-prover-found-facts-v1 D11.
> 
> **How I checked it**
> - **New tests:** there are three: the proved cases, a second caller whose list may be too short, and a `pub` function. With empty caches the first fails on the old compiler and passes on the new one. The other two pin sites that must stay checked, so they pass on both.
> - **Existing tests:** I ran every compiler test that has a `.bounds` file or runs `--bounds` or `lower-std`, at both settings. Four expectations changed, all to more claims or more proofs, and I re-recorded them.
> - **Other checks:** clippy, pre-push and the proof-book check are green. I refreshed the `packages/logic` proof book, which the change had made stale.
> 
> **Unproved counts, same before and after**
> 
> | Package | index | overflow | division |
> |---|---|---|---|
> | compiler | 822 | 885 | 3 |
> | `std` | 8 | 52 | 6 |
> | `std` runtime | 6 | 48 | 1 |
> 
> The gain is in `packages/logic`, which this count leaves out: four reads there no longer need a check, one in `sv_smtlib` and three in `sv_xor`.
> 
> **Different from the issue**
> - `0 < marks.len()` is still asked beside the largest index. Replacing it would have lost the proof of `marks[0]` where a caller proves only that much.
> - The caller with the short list hands one of unknown length behind `!is_empty()`. A list that is provably too short is refused at the call (`NK1207`), even behind a guard the compiler cannot decide.
> - At most four lists per function are asked. `Array` parameters are left out, because their length is in the type.
> - `WALK_VERSION` went from 98.3 to 98.4, as a change that only proves more requires. Until a file changes, a developer's cache can still show the old "checked" answer for it.
> 
> **Limits that remain**
> - Only the largest index of a list is asked. If the body guards `marks[5]` itself but reads `marks[1]` bare, a caller that proves only two elements leaves `marks[1]` checked.
> - A fixed index above 0 into a list field of `self` (`self.heap[1]`) gets no claim. The issue names only parameters.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
