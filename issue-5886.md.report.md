Result: done
Tests: `a_call_two_walks_down_takes_the_copy_of_its_own_turns` failed before and passes now, moved out of `known/`; new `two_walks_in_one_another_give_each_call_the_copy_of_both_turns`; `nikaia test --both-settings` on 878 name filters around walks, functions, parameters and `catch`: 894 passed, 0 failed; parser-generator 12 passed; toml 3 passed, 1 failed (`unknown_keys_are_skipped`, the known #6032)
Gate: green
Deviation: loops over another type parameter's list, over functions and over parameters inside a turn now have turns of their own too; a caught error shared by several walks of one turn has no name where they disagree
Found: none
Needs: none
Changelog: A call inside walks nested in one another takes the copy made for its own turn of every walk around it, instead of another turn's copy.
Issue: complete
Owner: none
Comment: none
Friction: the builder ran out of time on a defect of its own (#5009), fixed first
Pushed: local 7c7d13d2d0114d644fda24befaf9043575dc34c8
Commit: A node's turn is the whole path of turns around it (Fixes #5886)
Supervisor: 2026-12-28: finished and accepted by the main session
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
