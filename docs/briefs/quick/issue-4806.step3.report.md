Result: partial
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_takes.rs tests/compiler/tests/known/a_block_local_shadows_what_is_read_next.nika tests/compiler/tests/known/a_block_local_shadows_what_is_read_next.stdout tests/compiler/tests/a_block_local_shadows_what_is_read_next.nika tests/compiler/tests/a_block_local_shadows_what_is_read_next.stdout tests/compiler/tests/a_block_that_gives_out_the_outer_variable_hands_it_over.nika tests/compiler/tests/a_block_that_gives_out_the_outer_variable_hands_it_over.stderr tests/compiler/tests/a_value_given_out_of_a_block_is_the_blocks_own.nika tests/compiler/tests/a_value_given_out_of_a_block_is_the_blocks_own.stdout
Commit: A value given out of a block is the block's own local, not the outer variable of the same name
Body: The value a block, an `if` or a `match` arm comes to is handed over after its names have ended, and the name was looked up again there. The taking now belongs to the binding the read resolved to (`CheckFacts::declared`). So NK2105 (in a statement, a loop and a lambda), NK1331 for an outer `immutable` and NK2108 for an outer `mut` parameter no longer name the wrong variable.
Part: #4806
Gate: green
Changelog: A block, an `if` or a `match` arm that gives out a local of its own no longer hands over an outer variable of the same name: correct programs were refused with NK2105, NK1331 or NK2108.
Reviewed: a6d8ca10d326c8f69bcf8c2558eead39a97bb39f5aa7dc6c7c5bc4b9d3a99881
Pushed: local 092b662fbc90bdf6181fc6a5ab2aa43f9a99aad4
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
