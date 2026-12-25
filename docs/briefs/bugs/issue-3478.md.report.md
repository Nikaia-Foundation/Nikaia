Result: done
Files: crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/grammar_run.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/contracts/throws.rs crates/nikaia/src/grammar_run.rs tests/compiler/tests/throw_a_local_error.nika tests/compiler/tests/throw_a_local_error.stdout tests/compiler/tests/a_struct_of_views_thrown_into_a_typed_channel_owns_its_text.nika tests/compiler/tests/a_struct_of_views_thrown_into_a_typed_channel_owns_its_text.stdout
Commit: A thrown local raises its own type, and a struct of views thrown into a typed channel owns its text
Body: The checker records each throw's named type in CheckFacts.thrown_types, and the throws inference (contracts/throws.rs contribution) reads it where the thrown expression names no type, so `let e = Bad {..}; throw e` makes the function fail with Bad and the caller reads error.line, not NK1343. Then `throw s.error(..)` became typed, which showed a defect on the path: a struct of views thrown into a typed channel kept a view into the frame (rustc: cannot return value referencing local `__keep_866`, also with a free function on the unfixed tree). emit_core_flow now calls __owned() for every channel, not only the box. grammar_run.rs: the driver now fails with Thrown<CheckWall>, unwrapped with split(). Rust added for #557/#125: the throws.rs fallback (3 lines) and the grammar_run.rs map_err.
Fixes: #3478
Tests: tests/compiler --filter throw 58/58, --filter grammar 134/134, both new tests --both-settings green; throw_a_local_error failed before (NK1343 on both calls), a_struct_of_views_thrown_into_a_typed_channel_owns_its_text failed before (rustc __keep_866); pre-push green, --only expectations green (894), clippy clean, lower-std fixpoint stable
Gate: green
Deviation: one commit, not two: the emitter fix and #3478 share the lowered.rs digest and nikaia.proofs hunks
Found: none
Needs: none
Changelog: A thrown local raises its own type: `let e = Bad { line: n }; throw e` lets the caller read `error.line`; a struct of views thrown into a typed channel owns its text
Issue: complete; the traced cause (throws.nika a_contribution, error_type of a variable) was right
Friction: nikaia fmt on emit_core_flow/check_core_expr/check_facts.nika rewrites hundreds of unrelated lines (the files drift from fmt), so own hunks had to be re-applied by hand
Reviewed: f5672b5da8089e0a919b997d4c9942fa86e5822ae21331b42235ed86900ad1c6
Pushed: local 9ae0dde6bcff799a38d86ce16e2d1223f22b33a9
Disk freed: none; cache 2.0G, / 3.7G free (91%), no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
