Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/views.nika tests/compiler/tests/a_local_list_of_views_handed_to_a_keeper_is_kept.nika tests/compiler/tests/a_local_list_of_views_handed_to_a_keeper_is_kept.stderr tests/compiler/tests/a_local_list_of_views_only_read_by_a_call_is_not_kept.nika tests/compiler/tests/a_local_list_of_views_only_read_by_a_call_is_not_kept.stdout
Commit: A local list of views handed to a call that only reads it is not kept
Body: Met on the way to #1164: its helper calls itself with a local `Vec[CheckArm]` and was refused with NK2302. `local_vec_handed_back` (views.nika) counted any use of a local list but push, extend, len, index and for as leaving, while a local struct handed to a reading function was already lent (#1152, #818). A list is now read there too, by a free function or by a method of `self` or of a parameter, where the callee does not keep it, takes no `mut` argument and hands back nothing that can hold a view.
Part: #1164
Tests: a_local_list_of_views_only_read_by_a_call_is_not_kept is refused with NK2302 on $NIKAIA_OLD and runs now; a_local_list_of_views_handed_to_a_keeper_is_kept pins three shapes that stay refused; 749 programs (kept, keeps, local_list, local_vec, _view, views_) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A local list holding views may be handed to a function or method that only reads it; the checker no longer refuses it as kept (NK2302, ADR-views-v5 D5).
Issue: complete
Friction: none
Reviewed: 4386e8a7dc2f3dab664699349b807b0bfa9b9582d7f766ea2c5d36af90f46714
Pushed: local 60bdf4ec9ed14a50e0d72cef3783638f17d29a58
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
