Result: partial
Files: crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_raw_pointer_used_after_its_list_changed_is_refused.nika tests/compiler/tests/a_raw_pointer_used_after_its_list_changed_is_refused.stderr tests/compiler/tests/a_raw_pointer_used_after_its_list_moved_is_refused.nika tests/compiler/tests/a_raw_pointer_used_after_its_list_moved_is_refused.stderr tests/compiler/tests/a_raw_pointer_used_after_its_list_got_a_new_value_is_refused.nika tests/compiler/tests/a_raw_pointer_used_after_its_list_got_a_new_value_is_refused.stderr tests/compiler/tests/a_raw_pointer_used_after_its_list_was_handed_over_is_refused.nika tests/compiler/tests/a_raw_pointer_used_after_its_list_was_handed_over_is_refused.stderr tests/compiler/tests/a_view_used_after_a_write_through_a_raw_pointer_is_refused.nika tests/compiler/tests/a_view_used_after_a_write_through_a_raw_pointer_is_refused.stderr tests/compiler/tests/a_call_given_a_raw_pointer_and_a_view_of_its_place_is_refused.nika tests/compiler/tests/a_call_given_a_raw_pointer_and_a_view_of_its_place_is_refused.stderr tests/compiler/tests/a_raw_pointer_taken_again_after_its_list_changed_runs.nika tests/compiler/tests/a_raw_pointer_taken_again_after_its_list_changed_runs.stdout
Commit: A raw pointer into a place ends at its move or change (NK2306), and a write through it changes the place for views (NK2305)
Body: view_changes.nika tracks `raw::address`/`address_mut` (and `offset`/`reading`/`cast` of one) as a pointer view of its place: a move, `keep` hand-over, new value or change not through it, with the pointer used later, is NK2306 (ADR-pointers-v1 D4); `p.write`, `p[i] = x` or handing a PointerMut to a call changes the place, so a view of it used later is NK2305, and a call given a PointerMut and a view of the same place is NK2305 (D5). A pointer to a whole variable is not ended by a move (a copied number), only by a change.
Part: #2575
Pushed: local 9680be1fbde5ad9508583b36d3ebc068da227464
Tests: 7 new tests/compiler programs (6 refusals accepted by the unfixed compiler 5b2d53703d6d, checked; 1 run); `nikaia test --both-settings --project tests/compiler --filter pointer` 20 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Raw pointers end with their place: a raw pointer used after its place was moved, handed over or changed other than through it is refused (NK2306), and a write through a `PointerMut` counts as a change for the place's views (NK2305).
Issue: fits I1-I13; large (11 items), better split per D-section (D4/D5, D6, D8, D10, D11)
Owner: none
Comment: #2575 Built in this run: D4 (NK2306 on move, keep hand-over, new value, change) and D5 (NK2305 on write through a pointer and on a call given a PointerMut and a view of its place). Left: D4 the place ending (pointer kept past the block of its place) and the inserted-move note, item 6 (NK2307), item 8 (ledger), item 10 (NK1309 unsafe-pointers), item 11 (Miri in CI).
Friction: none
Disk freed: none (cache 841M, 11G free; new entry rlib/df8bcfe6 803 MB)
Reviewed: b26241f4ba02d8044d950a1a3e0940f7e15a569677b25b793271e6eafdee0bb3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
