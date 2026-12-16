Result: done
Files: crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_function.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_parameter_handed_back_and_stored_into_another_outlives_it.nika tests/compiler/tests/a_parameter_handed_back_and_stored_into_another_outlives_it.stdout
Commit: A parameter handed back and stored into another outlives it
Body: emit_function bounds 'r: 'a when the parameter a function hands back as a view is also stored into a mut parameter's items; rustc refused the push before (NK1343). Found while building the fix for #2989.
Part: #2989
Tests: a_parameter_handed_back_and_stored_into_another_outlives_it passes --both-settings; it fails on the unfixed binary with NK1343
Reviewed: 483910d6f651b4b853895e8c29659240178f7652dc625f5b63f0b15fc8563fa8
Pushed: local 39c524af272c66b78a37100a2dff77f9b8ebb2df
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
