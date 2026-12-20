Result: done
Files: crates/nikaia-std/src/runtime/paths.nika crates/nikaia-std/src/runtime/lowered/paths.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/specification/EXPECTED.txt tests/compiler/tests/a_line_read_from_standard_input_is_data_from_outside.nika tests/compiler/tests/a_line_read_takes_no_trusted_option.nika tests/compiler/tests/a_line_read_takes_no_trusted_option.stderr tests/compiler/tests/a_path_guard_is_a_fact_after_it.nika tests/compiler/tests/a_path_guard_is_a_fact_after_it.stdout tests/compiler/tests/a_path_is_one_component_or_below_its_root.nika tests/compiler/tests/a_path_is_one_component_or_below_its_root.stdout tests/compiler/tests/a_path_precondition_without_its_guard_is_refused.nika tests/compiler/tests/a_path_precondition_without_its_guard_is_refused.stderr tests/compiler/tests/a_root_for_a_walked_directory_keeps_its_names_inside.nika tests/compiler/tests/a_root_for_a_walked_directory_keeps_its_names_inside.stdout
Commit: std::path::is_component and is_below, fs::Root::join and path; io::read_line and read_exact take no trusted: (ADR-raw-sinks-1 D12-D14, D16.1)
Body: New runtime/paths.nika (is_component, is_below, root_join, root_path), lowered; lib.rs re-exports std::path and adds it to the prelude (the only Rust: wiring, plus two clippy allows on runtime for lowered code); emit_core_calls maps fs::Root::join/path to root_join/root_path as time_spans does; std.contracts entries; read_line/read_exact signatures lose trusted:; Part III 17 (30-nikaia-tooling.md) gets Root::join/path, std::path and the D16.1 sentence; EXPECTED.txt regenerated.
Fixes: #2300
Tests: 5 new tests/compiler/tests programs + the changed a_line_read_from_standard_input pass; on the old binary a_line_read_takes_no_trusted_option and a_path_guard_is_a_fact_after_it failed (option accepted; NK1186 no std::path); it specification:: contracts:: shipped_ledger:: 71 ok; nikaia-std --lib 24 ok; clippy, fmt, pre-push green
Gate: green
Deviation: the module is runtime/paths.nika re-exported as std::path (#1976's runtime pattern; no src/path.nika build step exists); the trusted: refusal lives in a new test a_line_read_takes_no_trusted_option (NK1109), not in an edited existing one
Found: none
Needs: none
Changelog: A path from outside can be proved safe — std::path::is_component and is_below are pure predicates whose guard is a fact for the prover; fs::Root::join and fs::Root::path walk a directory under the same check; io::read_line and io::read_exact no longer take trusted: (ADR-raw-sinks-1 D16.1).
Issue: wrong: a_file_or_stdin_read_is_untrusted_unless_marked uses io::read_to_string(trusted: true), which D16.1 keeps, so it needed no change; step 2 (register both in the prover) needed nothing, prover_std_properties registers every pure sync bool std function from the ledger
Owner: none
Comment: none
Friction: none
Disk freed: old binary copy removed; project-tests cache 837M, disk 9.6G free (76%); new entry over 100 MB: rlib/af187e66 341M
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 50c2147812dc99c96cdf71c02e9cdec1d450a8c019b659d1d583dddaa731239d
Pushed: local 7945a96320330156f7d4e09f52743c5cc1193b38
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
