Result: done
Files: crates/nikaia-std/src/compiler/check_core_places.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_places.rs tests/compiler/tests/cli_args_index_refused.nika tests/compiler/tests/cli_args_index_refused.stderr tests/compiler/tests/an_index_of_cli_args_by_an_open_number_is_refused.stderr tests/compiler/tests/a_raw_sink_warning_leaves_an_untold_type_refused.stderr
Commit: An index on cli::Args is refused naming cli::Args and pointing to nth(i) ?? default, not NK1245's write-the-type-down help
Body: check_core_index (check_core_places.nika) refuses a read index whose receiver is `cli::Args` (the_command_line) under NK1245 with its own title, note and help (`<receiver>.nth(i) ?? default`), counts it as said, and returns Unknown, so the generic NK1245 of a_value_of_no_known_type does not follow; NK1245's wording for other receivers is unchanged; two .stderr baselines re-recorded for the new text.
Fixes: #2747
Pushed: local ff95ce1f226a32da142bf4a79a603ed279f48b7b
Tests: tests/compiler cli_args_index_refused (new; FAILED on $NIKAIA_OLD, passes now), an_index_of_cli_args_by_an_open_number_is_refused and a_raw_sink_warning_leaves_an_untold_type_refused re-blessed and pass; probe also covers `let x = args[1]` and `g(args[1])`; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: the check sits in check_core_index (check_core_places.nika) rather than check_arith.nika as I11 named: only there is the receiver's type known; the code is NK1245 with the new text (no NK block was reserved)
Found: none
Needs: none
Changelog: An index on `cli::Args` is refused with a message naming `cli::Args` and pointing to `args.nth(i) ?? default`, instead of NK1245's "write the type down" help.
Issue: wrong I11: the receiver type is known in check_core_index (check_core_places.nika), not in check_arith.nika's a_value_of_no_known_type, which sees only the expression
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, / 16G free, no new entry over 100 MB)
Reviewed: fbcc21dfa4001313143e2b872ffb68c94bc0b694343f45ed4aeaabb3b851547d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-30: auto-accepted (Result/Deviation as written)
