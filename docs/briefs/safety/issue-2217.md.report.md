Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/trust.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/trust.rs crates/nikaia/src/project.rs docs/specification/adr/adr-raw-sinks-1.md tests/compiler/tests/a_function_handing_back_an_unguarded_part_is_outside.stderr tests/compiler/tests/a_guarded_name_joined_to_a_clean_part_is_a_program.stderr tests/compiler/tests/a_list_filled_from_outside_is_outside.stderr tests/compiler/tests/a_sink_in_a_called_function_is_asked_at_the_call.stderr tests/compiler/tests/the_program_of_process_run_is_a_raw_sink.nika tests/compiler/tests/the_program_of_process_run_is_a_raw_sink.stdout
Commit: NK1308's help at process::run shows the literal match; --trust lists the raw sinks the build allows; D10's example writes else (ADR-raw-sinks-1 D10)
Body: The help of NK1308 at the program of process::run now shows the match line, `let editor = match env::var("EDITOR") ?? "" { "vim" => "vim", "nano" => "nano", else => "vi", }` (prover_walk.nika raw_sink_finding); the four .stderr tests that print it changed only by that line. ADR-raw-sinks-1 D10's example writes `else => "vi",` for `_ => "vi",`. `--trust` listed no [allow] key at all before; a new trust.nika render_allowed closes the report with "raw sinks allowed data from outside unproved ([allow] and --allow):", one word of settings.words.allow per line or "none - every raw sink asks for a proof"; project.rs's explain host appends it (3 lines of Rust adapter, no other way to reach the resolved settings). New test the_program_of_process_run_is_a_raw_sink covers stdin -> NK1308 with the help, a literal program, the literal match, a non-literal arm keeping NK1308, [allow] untrusted-program = true, and --trust with and without the key.
Fixes: #2217
Tests: new the_program_of_process_run_is_a_raw_sink passes, failed on the old binary (help line and --trust listing missing); tests/compiler 17 touched programs (the four re-recorded .stderr, the --trust and raw-sink programs) ok; it map_trust:: single_file_verbs:: project:: 88 ok; cargo test --lib project:: 10 ok; clippy, fmt, pre-push green; lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK1308 at `process::run` shows the literal `match` to choose a program, and `--trust` lists the raw sinks `[allow]` and `--allow` let through (ADR-raw-sinks-1 D10).
Issue: broke I5: To build item 3 says --trust lists "the other [allow] keys" while it listed none of them, so the item was a new section, not one more key
Friction: none
Disk freed: none; target/nikaia-project-tests 2.9G, / 7.3G free; new cache entries over 100 MB: rlib/df8bcfe6 850M, rlib/af187e66 343M, rust-library-splice/959a409e 773M, rust-library-user/959a409e 840M
Reviewed: 6a345f8ac2237dcf2d96134be5c0f09ca9ef3a7bc92d881a9a9023e0efb527a1
Pushed: local 8104d9480a4a18d31cc6a24968c010f15d82a9cb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
