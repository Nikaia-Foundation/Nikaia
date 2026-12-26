Result: done
Files: crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/lent_list_of_views_handed_on.nika tests/compiler/tests/lent_list_of_views_handed_on.stdout tests/compiler/tests/lent_list_of_views_keeps_its_root.nika tests/compiler/tests/lent_list_of_views_keeps_its_root.stdout
Commit: A place filled from a lent list of views views what its elements view, not the list (#3327)
Body: `vc_kept_in_places` made the `mut Vec[ref U]` a call fills from a lent `ref Vec[ref T]` (ledger `stores` `out:nodes`) a view of the list itself, so handing the list on to a callee that keeps it while the filled place was read drew a false NK2305; and the place did not view what the elements view, so a new value for that root was accepted and Rust refused the program (NK1343). New `vc_stores_its_elements` reads the same shape `emit_stores_its_elements` lowers off the ledger's signature; such a place now views the roots of the views kept under the list's name. Tests `lent_list_of_views_handed_on` (NK2305 before) and `lent_list_of_views_keeps_its_root` (NK1343 before).
Changelog: A list filled from a lent list of views now views what the elements view, not the list: the list can be handed on while the filled one is read, and a new value for what the elements view keeps the old one for the filled list.
Part: #3327
Tests: lent_list_of_views filter --both-settings 3/3 (the two new ones FAILED on the base binary: NK2305, NK1343); filter view --both-settings 341/341; clippy clean; pre-push adr-refs red on a_map_that_drops_entries_takes_owned_text_beside_views.nika (ADR-282, committed in b613d653e, not mine)
Gate: green
Reviewed: 148d92f58c47968b4a2b5a1c593f066a41349e90e179eb7fe00672f15afa397a
Pushed: local 48f0b879a24ac4b70401d52b7dd357abb4dc4735
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
