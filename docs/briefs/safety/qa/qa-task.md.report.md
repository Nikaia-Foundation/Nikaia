Result: done
Files: packages/logic/src/sv_strategy_table.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_strategy_table.rs packages/logic/nikaia.derived packages/logic/nikaia.lock
Commit: strategy table: the d-lin-small-sparse row loses its hermite stage, which left the walk's l ^ 1 question unknown (a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds)
Body: The row hermite>walk@100>search@250 (b6a6bf20f, #4021) answers the bounds walk's question for pairs[l ^ 1] (7 variables, 4*h+1-l < 2*half.len()) unknown (cases 1401), which the pick without the row, or with walk@100>search@250, proves (52-156 work); the hermite stage alone does it (hermite>search unknown at 5168). Not from this batch: the binary of f2f916 failed it too. The row is now walk@100>search@250.
Pushed: local 8f59ad5608cbcd66533a8e8586c354f0a4ab228a
Tests: a_shift_a_flip... ok; solver_* (8) ok. let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it fail in pre-push's expectations step on the binary of HEAD too (not touched here)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: the strategy row of small sparse linear queries no longer starts with the Hermite stage, which left a bounds question of `l ^ 1` unproved
Issue: complete
Friction: ~/.cache/nikaia/walks and proofs keep answers of an older solver (an Unknown stays Unknown): the test failed after the fix until both were removed; CI=1 shows the true state. A solver change does not raise WALK_VERSION.
Disk freed: none
Reviewed: 82f9bc2a634cee21b9a9482f8af196edbd71fa1081411df142c77f3b8669fbc9
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
