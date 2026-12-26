Result: done
Files: crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_fatal_error_thrown_here_and_by_a_child_reaches_its_arm.nika tests/compiler/tests/a_fatal_error_thrown_here_and_by_a_child_reaches_its_arm.stdout
Commit: A match arm on a fatal type the error set holds also takes it from a supervised child
Body: A `Handed` arm was written only for types outside the set, so a function that threw a fatal type itself and supervised a child throwing it rethrew the child's. Exposed by 8a269bb0ba: the throw walk now reads a list literal, so the closure in `supervisor::run([..])` puts its type into the set. Fixes process_exit::a_typed_error_crosses_the_pool.
Changelog: A supervised child's error reaches the arm that names it | A `match error` arm on a fatal type now also takes it from a supervised child when the function throws that type itself.
Gate: green
Reviewed: 7e7009e77ba8f9920ed7e6da1ab863b3ceea683541d7794dce444619bb61aa0a
Pushed: local 0831781ee656dec29bc1bf78bdee48e8113245fa
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
