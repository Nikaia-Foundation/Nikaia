Result: done
Files: crates/nikaia-compiler/src/emit_seeds.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_seeded_call_in_a_functions_tail_takes_its_hasher.nika tests/compiler/tests/a_seeded_call_in_a_functions_tail_takes_its_hasher.stdout
Commit: A call a function's tail or a choice hands back takes the function's hasher (NK1343)
Body: Found while writing the test of #3815. #3750 filled a call after return, or bound to a returned name, from the function's own hasher parameter; the value a body ends in, and the ends of an if, a match, a block, a ?? and a catch, still took the package's hasher, and rustc refused Table<Fast> where Table<__S0> was asked. emit_seeds_tail_calls opens those calls, and emit_seeds_handed and emit_stmt_open_calls follow a choice to its ends (emit_seeds_ends).
Part: #3815
Pushed: local 0e7f58aee8c6af7bb2da467dcb26d94afdd781bc
Tests: a_seeded_call_in_a_functions_tail_takes_its_hasher fails on $NIKAIA_OLD (NK1343), passes with the fix
Gate: green
Changelog: A function whose last value is a call that makes a struct holding a map, plainly or in an `if`, a `match`, a `??` or a `catch`, builds; it was an internal compiler error.
Reviewed: ef445a23dbc24cb0ba8e0ebfc49505cfe67c74ed2022fc12b1c7f1023d5e452b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
