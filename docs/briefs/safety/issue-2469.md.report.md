Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs tests/compiler/tests/a_path_guard_ending_in_exit_proves_the_name.nika tests/compiler/tests/a_path_guard_ending_in_exit_proves_the_name.stdout tests/compiler/tests/a_path_guard_ending_in_exit_proves_the_name.stderr
Commit: A path guard whose branch ends in process::exit proves the name (ADR-raw-sinks-1 D14)
Body: The prover treats a statement call of process::exit like panic, a branch that always leaves (prover_expr_stmt), so the guard's negation is a fact after the if; always_leaves (the guard of a function's returned name) also counts a block ending in process::exit. exit always throws Exit (ADR-345).
Fixes: #2469
Pushed: local 28d94fee6657fe089f27535e040fcfb50fddbbad
Tests: new a_path_guard_ending_in_exit_proves_the_name passes (both settings) and FAILED on the old binary (four NK1308, now only the unguarded control); a_path_guard_* and a_guarded_name_joined_to_a_clean_part_is_a_program unchanged (both settings); all 30 tests/compiler programs using process::exit pass; the issue's probe gives no NK1308; pre-push green; cargo fmt clean
Gate: green
Deviation: To build 1 asks for any function whose return type is Never: the checker's Ty has no never type (check_shapes.nika exits(): only throw, return and the prelude panic), so the prover names process::exit as it names panic, resolved through prover_called with use aliases
Found: none
Needs: none
Changelog: A path guard whose refusing branch ends in process::exit(..) now proves the name after it, as one ending in return does (ADR-raw-sinks-1 D14)
Issue: wrong I7: the issue says the type checker already treats a Never-returning call for reachability; it has no Never type and treats only panic (check_shapes.nika CheckState::exits)
Friction: none
Disk freed: none; cache 1.3G, disk 5.6G free, no new entry over 100 MB
Reviewed: 8de20df493cf05c61d15d1c9b03581c0a640f46eb9b2b211b3c7a6bbbad96d83
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
