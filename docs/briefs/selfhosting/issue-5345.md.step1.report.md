Result: partial
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_part_handed_to_a_mut_parameter_of_a_function_value_is_lent.nika tests/compiler/tests/a_part_handed_to_a_mut_parameter_of_a_function_value_is_lent.stdout
Commit: check: a part handed to a `mut` parameter of a function value is lent, not given away
Body: `for mut arm in arms { job(arm.body) }` with `job: fn(mut Blk) sync` drew NK1131, though a named function's `mut` parameter takes the same part. The walk of the arguments of code now knows which parameters its type says `mut` for (Part I 5.4 C, ADR-views-v5 D1). Needed by the fix of a type's rule in nested blocks.
Part: #5345
Pushed: local 09a5a5f979f38377fdb4330a19872d09f982d21d
Tests: a_part_handed_to_a_mut_parameter_of_a_function_value_is_lent green at both settings, fails on the unfixed compiler (NK1131 twice)
Gate: green
Changelog: A part of a borrowed value (`arm.body` in a `for mut`, `self.body`) can be handed to a `mut` parameter of a function value; it was refused as given away (NK1131).
Reviewed: 96081c8c2592208eb78458227602de328d7bee544d473f7676ae3661d49fe235
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
