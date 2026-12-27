Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/spelling.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs tests/compiler/tests/a_list_made_with_room_ahead_starts_empty_for_the_bounds.nika tests/compiler/tests/a_list_made_with_room_ahead_starts_empty_for_the_bounds.stdout tests/compiler/tests/a_list_made_with_room_ahead_starts_empty_for_the_bounds.bounds
Commit: bounds: a list made with Vec() or Vec(capacity: n) starts at length 0, as [] does
Body: bounding_built gave a list literal its length but not the constructor, so sizing std::bigint's buffers with Vec(capacity: n) turned three proved indexes into checked ones; Vec() and Vec(capacity: n) now bind the length to 0 (Part I 10, ADR-149 D5). The new proofs it finds elsewhere: spelling.nika's d (Vec()) and sv_simplex's came_end/left_end (Vec(capacity:)). The test's .bounds was recorded on the unfixed compiler first: lines 23 and 34 were "checked: the length of another list", now proved.
Part: #2798
Reviewed: 907d290c0795f2e8be41e807c2213cf9c2849bd2134ab3a21a2e779b82304f7b
Pushed: local 151cc11485982654e7c7101a4855acac020e51aa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
