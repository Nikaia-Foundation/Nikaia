Result: done
Files: crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/a_pub_parameter_at_a_raw_sink_is_from_outside.nika tests/compiler/tests/a_pub_parameter_at_a_raw_sink_is_from_outside.stdout tests/compiler/tests/a_pub_parameter_at_a_raw_sink_is_from_outside.stderr
Commit: A pub function's parameter at a raw sink is warned in its body (ADR-raw-sinks-1 D6)
Body: ProverWhere gains `public` (a pub function, not main nor a test, set in prover_function); raw_sink_part reports, in pass 2, a parameter of such a function that reaches a raw sink unguarded, as NK1308 in the body, with the note that a caller the compiler cannot see chooses the value; pass 1 still carries the sink to callers, a guard (process::is_operand, path guards) still clears it, private functions are unchanged.
Fixes: #2366
Tests: new a_pub_parameter_at_a_raw_sink_is_from_outside FAILED on the unfixed binary ($NIKAIA_OLD, no NK1308 in run_it/list_raw) and passes now; tests/compiler --both-settings filters raw_sink 12, outside 43, path_guard 7, root 17, guarded 7, process 10, a_pub_parameter 2, library 15, dependency 14 all green; lower-std fixpoint holds (second build compiled nothing); clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Raw sinks: a `pub` function's parameter that reaches a raw sink unguarded now draws NK1308 inside the function too, not only at callers that hand it outside data (ADR-raw-sinks-1 D6).
Issue: wrong I7: seeding pub parameters as outside sources in prover_function was not the fix (it would also taint what `assert` preconditions prove); the fix is a pass-2 report in raw_sink_part keyed on a `public` flag of ProverWhere
Owner: none
Comment: none
Friction: none
Disk freed: 0 (3.3G free, above 3072 MB); cache 3.2G; new entries over 100 MB: rust-library-splice/b56ad4d9 903 MB, rust-library-user/b56ad4d9 880 MB (library/dependency test runs)
Reviewed: 19717c5f739e861c652fcebc4e14fc3ae92c9b1148e5fcc9ae538e791a084981
Pushed: local 9aa6cf48a40d0715af5a2c9fcd1005fdf898f606
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
