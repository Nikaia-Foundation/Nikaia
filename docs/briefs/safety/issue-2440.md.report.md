Result: done
Files: crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_root_bound_to_a_name_is_judged_where_it_is_used.nika tests/compiler/tests/a_root_bound_to_a_name_is_judged_where_it_is_used.stdout tests/compiler/tests/a_root_bound_to_a_name_is_judged_where_it_is_used.stderr
Commit: A root bound to a name is judged as a raw sink where a call opens a path under it (ADR-raw-sinks-1 D11)
Body: Probe `let dir = cli::args().nth(1) ?? "."; let at = fs::Root::Dir(dir); println(fs::read_to_string("x", at))` under `nikaia check` gave `Checked a.nika` with no warning, though ADR-raw-sinks-1 D11 makes a `Dir` root from outside NK1308; the same with the root written in the call already warned, and `let at = fs::Root::Anywhere; fs::read_to_string(p, at)` with `p` from args was missed too (D2). Traced cause: prover_walk.nika prover_raw_sink matched the root only as written at the argument (raw_sink_dir, raw_sink_anywhere); a local bound to a root was not followed. Fix: ProverScope gains `roots` (a name bound by an immutable single-name `let` to a `Dir`/`Anywhere` root, with its value; dropped on rebind, kept by `blind`), prover_let fills it, and prover_raw_sink reads each argument through raw_sink_root. Now both probes warn as the written forms do; a name bound to `fs::Root::Dir(".")` stays clean.
Fixes: #2440
Tests: new tests/compiler a_root_bound_to_a_name_is_judged_where_it_is_used FAILED on the unfixed binary (no stderr) and passes --both-settings on the new one; parser_grammar_* (4), fs_a_walk_stays_inside_its_root, fs_a_name_is_checked_against_its_root, a_root_for_a_walked_directory_keeps_its_names_inside, a_root_built_from_outside_is_a_raw_sink, a_path_guard_* (2) green; lower-std fixpoint stable (lowered.rs digest unchanged on the second build); cargo clippy -p nikaia-std --features compiler -D warnings clean; pre-push green (page-examples skipped)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A file root bound to a name (`let at = fs::Root::Dir(dir)`, `let at = fs::Root::Anywhere`) is judged as a raw path sink at the call that uses it, as a root written in the call is (NK1308, ADR-raw-sinks-1 D2, D11).
Issue: wrong I7: the suspected cause (`root_part` outside `test` in prover_raw_sink) was not it; the `in_test` return does not apply, the root was only recognised when written in the call, not through a local bound to it
Friction: none
Disk freed: none (project-tests cache 1.6G, / 14G free, no new entry over 100 MB)
Reviewed: b7252f7f6ada2223dcdae67a79ce75f5e3e77d27920cf582c6f18dfd1df6fd61
Pushed: local ead68d6919361bb97474bfd19e30264aaaeb6871
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
