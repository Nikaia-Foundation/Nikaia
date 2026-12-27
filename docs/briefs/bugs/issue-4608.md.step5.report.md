Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs tests/compiler/tests/a_view_of_an_interpolated_text_in_a_let_is_held.nika tests/compiler/tests/a_view_of_an_interpolated_text_in_a_let_is_held.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: A view of an f-string kept in a let holds the text first, and one of a + assigned past its block goes into the keep
Body: `let s = f" z{n} ".trim()` was NK1343, "temporary value dropped while borrowed": the emitter's hold rule named a call's result and a `+`, not an f-string; the keep plan of an assignment read after its block named only the call (ADR-tether-v1 D24).
Part: #4608
Tests: the test failed before with NK1343
Gate: green
Reviewed: f502803a53ce254b720481f2cb53ef8fcd95f099f5678e343b42d4142b2781a1
Pushed: local 2d21d99c814595607cac496d4d641230e1116082
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
