Result: done
Files: crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_shape.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_shape.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs tests/compiler/tests/a_code_parameter_named_like_a_function_is_not_that_function.nika tests/compiler/tests/a_code_parameter_named_like_a_function_is_not_that_function.stdout
Commit: bounds: a call of a parameter that holds code is not the function of its name
Part: #5217
Body: In `fn run(least: fn(ref Vec[i64]) -> i64 sync)`, `least(marks)` was resolved by its name alone to the file's function `least`: what that function returns (inlined, `ensures`, found returns) and what it writes (its frame) was taken for the code handed in. `marks[at]` was then proved and lowered unchecked, and a read of `marks[900]` of a list of three ran past its end (it printed 0). `frame_shadowed` names each function whose name a body of the file binds and calls; in that file nothing is known of a call by that name. `let first = first(xs)` runs the function before the name is bound and keeps its proofs. Walk version 64.0: a kept walk may hold such a proof.
Tests: a_code_parameter_named_like_a_function_is_not_that_function (fails on $NIKAIA_OLD: both reads proved); 441 tests with --bounds, --asserts or a .bounds file green; lower-std --bounds --asserts line for line as before (11,966 lines)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An index is no longer proved by the function whose name a code parameter happens to have: `least(xs)` of a parameter `least: fn(...)` runs what was handed in, so what the function `least` returns or writes says nothing of it
Issue: complete
Friction: none
Reviewed: 1e7bdd172bc30f52daaf7c055a9ed8852e7467b64124e9fcb8dedd0b95ba757b
Pushed: local b3ed24e6fd5d540e8c2b7284c61f8f4cc3944554
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuncSFJP7sWdeUEALv
