Result: partial
Files: crates/nikaia-compiler/src/emit_calls.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_calls.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia/tests/it/reflection.rs tests/compiler/tests/a_bracket_call_of_a_walking_function_fails_and_pauses.nika tests/compiler/tests/a_bracket_call_of_a_walking_function_fails_and_pauses.stdout tests/compiler/tests/a_bracket_call_of_a_walking_function_fails_and_pauses.stderr
Commit: A bracket call of a function that walks T::fields hands on its failure and its pause
Body: `show[C]()` of a function that walks `T::fields` and fails, written as a statement, dropped the failure and the program went on; as a value, with a `catch` or pausing it was NK1343. The call is now named by its bracket's base and written with its `?` and `.await` once. A copy per type no longer draws rustc's "unnecessary braces" for its unrolled turns.
Part: #1108
Changelog: `show[C]()` of a function that walks `T::fields` hands on its failure and waits for its pause, as any call does; before, a failure in statement position was dropped
Reviewed: 5d20ac09cf4c6ca064ba1b880bbdd8c540ffd5f0a10435c23298ac0632b96b55
Pushed: local b23f2b4b0539281abe848e5f9aea7a7a57600301
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
