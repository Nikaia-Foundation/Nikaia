Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/text_tiers_write.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/text_tiers_write.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock tests/compiler/src/function_field_beside.nika tests/compiler/src/function_field_beside_caller.nika tests/compiler/tests/a_text_literal_binding_is_handed_to_a_mut_function_field.nika tests/compiler/tests/a_text_literal_binding_is_handed_to_a_mut_function_field.stdout tests/compiler/tests/a_function_field_of_another_file_changes_literal_text.nika tests/compiler/tests/a_function_field_of_another_file_changes_literal_text.stdout tests/compiler/tests/a_function_field_takes_literal_text_of_its_own.nika tests/compiler/tests/a_function_field_takes_literal_text_of_its_own.stdout
Commit: lowering: a text literal's binding handed to a `mut` function field is text of its own
Fixes: #4963
Body: The text-tier pass read `s.run(name)` as a method it knows nothing about, so `name` stayed the literal's `&str`. It now knows the function fields of the package's structs that take a parameter `mut` or `keep`, and hands the argument over as a call through a function parameter does.
Tests: a_text_literal_binding_is_handed_to_a_mut_function_field, a_function_field_takes_literal_text_of_its_own, a_function_field_of_another_file_changes_literal_text.
Gate: green
Changelog: A name bound to a text literal may be handed to a struct's function field that takes it `mut` or `keep`.
Reviewed: d31f1d2c31457326c2770051b0d07be7c916534248a69f54d5ac1847d4aad731
Pushed: local 46637d7c0ebe599b263b4a654770378c0afb129c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
