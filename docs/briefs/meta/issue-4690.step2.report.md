Result: partial
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_function_over_a_field_in_another_file.nika tests/compiler/tests/known/a_function_over_a_field_in_another_file.stdout tests/compiler/tests/a_function_over_a_field_in_another_file.nika tests/compiler/tests/a_function_over_a_field_in_another_file.stdout
Commit: A function over a reflected field is written by the file that declares it, whichever file's loop calls it (#4690)
Body: The declaring file gathers the copies of its field functions and shape walks from every file of the package, along the calls between them; a struct of another file is a struct to a field's kind.
Part: #4690
Tests: a_function_over_a_field_in_another_file (fails on 28f5034a02: NK1343, NK1127, NK1230)
Gate: green
Changelog: A function that takes a `meta::Field`, or a walk over a type's shape, can stand in another file of the package than the loop that calls it
Reviewed: 0efa8c24630562120db1981655c6349401f0b3191369cac850ba5567aa142bd3
Pushed: local 6f08412190d5b672fdc2c0bfdfcec70197380cdf
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
