Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_references.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_text_parameter_without_mut_handed_to_a_mut_one_is_refused.nika tests/compiler/tests/a_text_parameter_without_mut_handed_to_a_mut_one_is_refused.stderr tests/compiler/tests/known/a_text_parameter_without_mut_handed_to_a_mut_one_is_refused.nika tests/compiler/tests/known/a_text_parameter_without_mut_handed_to_a_mut_one_is_refused.stderr
Commit: lowering: a text parameter without `mut` handed to a `mut` one is NK1138
Body: The rustc error was already gone since the fix for #5154, but as NK1102 with a false note ("`n` is declared `ref String`") and a help that names what is already written. Cause, traced: `check_function.nika` types a lent `n: String` as a view, and `lent_to_a_mut_parameter` gave up on the view before it asked for the `mut` (ADR-views-v5 D3). It now asks, for `String` and `String?`, through a function field, a code parameter, a named function and a method. A view handed to a named `mut` parameter is told that the function changes it in place, not that it keeps it. The known defect moved into `tests/`.
Fixes: #5155
Tests: a_text_parameter_without_mut_handed_to_a_mut_one_is_refused failed on the old binary (NK1102) and passes; pre-push green with expectations (1157 tests) and warnings; clippy and fmt clean; lower-std at its fixpoint; it described_entries, indexing, optional_parentheses, options_only; tests/compiler function_field, function_value, text_parameter at both settings
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `String` parameter without `mut` handed to a `mut` parameter is refused with NK1138, which asks for the `mut`, instead of NK1102.
Issue: complete
Friction: `nikaia fmt` on check_references.nika and check_core_args.nika re-indents old broken-if hunks (#4100), which had to be taken out by hand
Disk freed: none; nikaia-project-tests 141M, / 15G free, no new cache entry over 100 MB
Reviewed: 2de4e9d7453858f50aa4449d2c42ac08ee10f1a47119c10e42bc0b23b1fbae19
Pushed: local 8c34edba8b957ffd29cb03cc3c19551bffabf0a4
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
