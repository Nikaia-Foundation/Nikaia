Result: partial
Files: tests/compiler/tests/known/a_change_inside_a_statement_is_unknown_to_the_claims_after_it.nika tests/compiler/tests/known/a_change_inside_a_statement_is_unknown_to_the_claims_after_it.stderr tests/compiler/tests/known/a_condition_that_changes_what_it_read_leaves_the_index_checked.nika tests/compiler/tests/known/a_condition_that_changes_what_it_read_leaves_the_index_checked.stdout tests/compiler/tests/known/a_condition_that_changes_what_it_read_leaves_the_index_checked.stops
Commit: tests: what a statement changes inside itself is still proved of the old value, as two known defects
Body: The prover keeps what it knew of a name a block or a call inside a statement changes, so 25 false claims are proved; and the bounds walk keeps an index's proof from an operand of a condition read before a later operand changed it, so the program reads past the end of the list.
Part: #5417
Reviewed: 3d4da943d4209a75bc01accd92626ffdf76762eba6a37c42c26e36e6aeeb08d5
Pushed: local 5e490b9558601678543f188689550fb7690cab7e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
