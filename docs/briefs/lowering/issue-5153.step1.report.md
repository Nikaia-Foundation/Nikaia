Result: partial
Files: tests/compiler/tests/known/a_change_through_a_function_value_while_a_view_is_read_is_refused.nika tests/compiler/tests/known/a_change_through_a_function_value_while_a_view_is_read_is_refused.stderr tests/compiler/tests/known/a_change_through_a_method_while_a_view_is_read_is_refused.nika tests/compiler/tests/known/a_change_through_a_method_while_a_view_is_read_is_refused.stderr tests/compiler/tests/known/an_argument_beside_one_a_function_value_changes_is_read_before_it.nika tests/compiler/tests/known/an_argument_beside_one_a_function_value_changes_is_read_before_it.stdout
Commit: known defects: a change through a function value or a method while a view is read
Part: #5153
Body: The four shapes of the issue, and the same gap at a method's `mut` argument, a type's function and a part handed to a function, with the output each should give.
Tests: each fails on HEAD's binary (NK1343, and a false NK2305 for the correct program)
Gate: green
Deviation: none
Found: none
Needs: none
Reviewed: 2f8b49e0256ad0d6ca6ab57ec761345b6fb45c8310cd5fa1a02363d504c9d91f
Pushed: local 1626f9a706952c5bc195d0726e5d97a8eba811e9
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
