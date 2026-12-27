Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_places.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_places.rs crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/first_last_past_a_jump_matched.nika tests/compiler/tests/a_nested_match_on_a_generic_element_got_past_a_jump_binds_by_reference.nika
Commit: 6a4d25ed A match on a field of a generic element got past a jump binds its parts by reference; 64c8d5af A name first or last handed back past a jump is a reference, as get's is
Body: The fix: check_core_stmt_got and check_core_stmt_got_by_a_match (D30, got_past_a_jump) matched only `get`; they now also take `first` and `last` (check_core_stmt_a_lending_read), for the `??`, `??`-chain and `match { null => return, x => x }` forms. A second defect, found when the fixpoint relowered prover_calls.rs and fixed in its own commit: check_places.nika an_owned_place ignored got_past_a_jump, so a nested match on a field of a `get`-bound element of a generic type (`Vec[Spanned[Out]]`) wrote `ref` inside an implicitly borrowing pattern (rustc refusal, on HEAD with `get` too)
Fixes: #2240
Pushed: local 64c8d5af1c6286cfa5a024a09c8de9fc8ab06bc0
Tests: first_last_past_a_jump_matched failed on the unfixed binary (4 rustc refusals: cannot explicitly borrow within an implicitly-borrowing pattern) and a_nested_match_on_a_generic_element_got_past_a_jump_binds_by_reference failed there too (1 refusal); both pass --both-settings now, as do 20 related get/first/last/view tests; lower-std fixpoint holds (second run changes nothing); pre-push green for both commits
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A list's `first()` or `last()` unwrapped with `??` past a jump and then taken apart by a `match` now compiles: the name is a reference to the element, as `get`'s is; a nested match on a field of a generic element got that way binds its parts by reference too
Issue: wrong I7: the cause was not emit_core_places.nika's emit_place_already_lent (it already names get/first/last) but the checker's D30 rule in check_core_stmt.nika (check_core_stmt_got, check_core_stmt_got_by_a_match), which knew only `get`
Owner: none
Comment: none
Friction: none
Disk freed: 0 (11G free, above 3G; target/nikaia-project-tests 725M; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
