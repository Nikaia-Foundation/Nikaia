Result: done
Files: docs/specification/adr/adr-prover-found-facts-v1.md crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/walk_view.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/walk_view.rs crates/nikaia-compiler/src/lowered/check_narrow.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_inproc.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_pb.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_sat.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_xor.rs tests/compiler/tests/a_function_of_another_file_keeps_the_length_of_what_it_writes.nika tests/compiler/tests/a_function_of_another_file_keeps_the_length_of_what_it_writes.stdout
Commit: bounds: a call of another file's function forgets only what its body writes
Fixes: #5217
Body: A free function of another file had no frame, so its call wrote every `mut` argument whole and the list's length was forgotten. Each file now derives its own functions' frames once (`frames_alone`), kept in `BoundsBeside.derived`; `frames_settled` takes one only while the methods it knows by name are declared nowhere to change more. A call into a third file writes everything it is handed. Walk version 64.1.
Changelog: A list keeps its proved length over a call of a function in another file that only writes its elements, so `marks[0]` after `marked(marks, 1)` needs no check
Reviewed: 8bb08b438cd0bb4a3e3fa7b0c18e6add53c9884898a85c35ad1483ba78d1e7f9
Pushed: local eaddd362ad3496655b8039dd25ce323a65b88974
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuncSFJP7sWdeUEALv
