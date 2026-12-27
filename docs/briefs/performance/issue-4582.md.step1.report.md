Result: done
Files: crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_coalesce_whose_fallback_pauses.nika tests/compiler/tests/a_coalesce_whose_fallback_pauses.stdout
Commit: A `??` whose fallback pauses lowers to a match, not a closure rustc refuses the `.await` in
Body: `a ?? f()` with a pausing `f` lowered to `index::or(a, || f().await)`, which rustc refused (NK1343); the fallback now takes the `match` form a failing fallback already takes. Met building the fix for #4582.
Part: #4582
Changelog: A `??` whose fallback reads a file or otherwise pauses no longer stops the build with an internal error.
Reviewed: 27e76fe7ebc5587baa17502058b4a471aab55e95a8be7df180365fdd02052191
Pushed: local 0977961f46c3d3d0341a310b456edbd3b028fef6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
