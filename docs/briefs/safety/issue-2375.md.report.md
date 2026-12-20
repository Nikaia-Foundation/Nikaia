Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prove_run.nika crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prove_run.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_function_handing_back_a_guarded_join_is_not_outside.nika tests/compiler/tests/a_function_handing_back_a_guarded_join_is_not_outside.stderr tests/compiler/tests/a_function_handing_back_a_guarded_join_is_not_outside.stdout tests/compiler/tests/a_function_handing_back_an_unguarded_part_is_outside.nika tests/compiler/tests/a_function_handing_back_an_unguarded_part_is_outside.stderr tests/compiler/tests/a_function_handing_back_an_unguarded_part_is_outside.stdout
Commit: ADR-raw-sinks-1 D14: a function handing back a guarded join is not outside
Body: prover_outside records a function in valued only where a returned value is not proved (literal_result renamed proved_result): a literal, an if/match/block of proved values, a let-bound proved join, or an f-string/+ of literals, guarded names and parameters that starts with a literal or a parameter; a guard `if x == "" || !path::is_component(x) { return/throw }` (or `return .. if`, is_below too, on either side of ||) guards a non-mut x after it, per block, forgotten on let/assignment/for; ProverOutside.leads keeps per proved function the parameter positions its result carries unguarded, and a call's result is outside only where an argument at a lead is outside (the sound reading of D14's "joined to a part not outside").
Fixes: #2375
Pushed: local 7059f4112a716656f1ef1dfe1572350d5a1e423e
Tests: new a_function_handing_back_a_guarded_join_is_not_outside failed on the unfixed compiler (3 NK1308) and passes; twin a_function_handing_back_an_unguarded_part_is_outside (4 NK1308: returned guarded param, outside argument at a lead, guard nested in an if, && guard); 66 touched NK1308/raw-sinks/is_component tests: 63 ok, 3 red on the old binary too with the same output (a_manifest_allows_untrusted_paths_per_operation_and_source, migrate_views3_writes_keep_from_the_ledger, nikaia_test_warms_the_program_std); lower-std fixpoint unchanged; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Safety: a function that returns a join of its arguments after a `path::is_component` guard (`return "" if !path::is_component(key)`) no longer makes its result outside; its result is outside only where an unguarded argument it returns is (ADR-raw-sinks-1 D14, #2375).
Issue: complete
Owner: D14 says a proved function's result is not outside "whatever its arguments are"; the build keeps it outside where an argument the function hands back unguarded is outside (leads), confirm that reading in the ADR text
Supervisor: 2026-11-20: confirmed; ADR-raw-sinks-1 D14 ("A function hands back its proof") already says the leads reading: a parameter handed back unguarded carries what the caller passes.
Comment: none
Friction: none
Disk freed: 0 (cache 1.6G, / 8.0G free of 252G, no new entry over 100 MB)
Reviewed: 8b02657d9657941041dc95d3968998c76a5dc8a26ab7e307202811e89daea096
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
