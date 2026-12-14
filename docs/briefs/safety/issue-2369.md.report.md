Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_guarded_name_joined_to_a_clean_part_is_a_program.nika tests/compiler/tests/a_guarded_name_joined_to_a_clean_part_is_a_program.stderr tests/compiler/tests/a_guarded_name_joined_to_a_clean_part_is_a_program.stdout
Commit: ADR-raw-sinks-1 D14: a guarded name joined after a clean part is admitted as the program of process::run
Body: The program sink of process::run in prover_raw_sink (prover_walk.nika) now takes the guard `path` (path::is_component or path::is_below) when its text starts with a part that is not outside (new raw_sink_clean_lead: a literal piece, or a clean first hole or `+` operand). `f"/r/{k}/x"` and `"/r/" + k` pass after the guard; `k`, `f"{k}"` and `f"{k}/x"` (relative to where it runs) stay NK1308, as does any unguarded join. The binding form (`let kept = f"/r/{k}/x"`) is NK1308 for paths and programs alike today; that is #2358's build.
Fixes: #2369
Pushed: local 2cc3293741eec9c5184b85b989f1a2a0eb065bd9
Tests: new a_guarded_name_joined_to_a_clean_part_is_a_program (.stderr/.stdout) FAILED on the unfixed binary, passes --both-settings; --filter raw_sink/guard/process_run/NK1308 45 passed; the 8 tests recording the program sink: 6 passed, migrate_views3_writes_keep_from_the_ledger and nikaia_test_warms_the_program_std fail on the unfixed binary too (red on develop); lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A name from outside that passed `path::is_component` or `path::is_below` and is joined after a clean part (`f"/r/{key}/x"`) is admitted as the program `process::run` runs (ADR-raw-sinks-1 D14); a bare or leading name stays NK1308.
Issue: complete
Owner: none
Comment: #2364 the joined guarded program form f"{dir}/{k}/bin" now checks clean (Fixes #2369); a binding of it (`let bin = f"..."`) still needs the binding carry of #2358.
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, / 8.4G free, no new entry over 100 MB)
Reviewed: c1a379a0f256269225164dd2e4ed8843fdcc91761cc63586f38ffe37c9ff668d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
