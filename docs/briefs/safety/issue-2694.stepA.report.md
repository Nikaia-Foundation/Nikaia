Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs tests/compiler/tests/a_path_made_under_a_root_and_bound_is_no_option.nika tests/compiler/tests/a_path_made_under_a_root_and_bound_is_no_option.stdout tests/compiler/tests/an_argument_of_process_run_is_a_raw_sink.nika tests/compiler/tests/an_argument_of_process_run_is_a_raw_sink.stdout
Commit: A root's path, a proved list and a function that never comes back prove an argument of process::run (ADR-raw-sinks-1 D18)
Body: A path joined under a root (`Root::Dir(x).join(n).path().to_text()`, bound or not) starts with the root's text; a list whose every push was proved passes into a parameter and through a `for`; a program function ending in `process::exit`/`panic` with no other way out ends a guard as `process::exit` does.
Part: #2694
Tests: a_path_made_under_a_root_and_bound_is_no_option and an_argument_of_process_run_is_a_raw_sink pass --both-settings
Reviewed: 8aa07cbc027046aa8be98ce5a0d683550434ca08c3534aed35853d069fa5d306
Pushed: local 5724e139ace3049f68b35c27666dd05737d217ff
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
