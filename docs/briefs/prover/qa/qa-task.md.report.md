Result: done
Files: tests/compiler/tests/a_bound_found_in_a_third_file_reaches_the_first.nika tests/compiler/tests/a_derived_precondition_refuted_in_another_file_is_removed.nika tests/compiler/tests/derived_preconditions_in_a_cycle_of_two_files_both_stand.nika
Commit: bounds graph tests: ask a text's emptiness with is_empty in three more tests, since len() on text is NK1383
Body: the three tests of f0f5c2665's batch wrote `exe.len() > 0` on a String (NK1383); now `!exe.is_empty()`, same as the two already fixed.
Pushed: local 2e6a5067613eb71664ba119cb26f8cdba53faf8b
Tests: the three tests pass (nikaia test --project tests/compiler --filter NAME)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: b2a918b172760d6ab895ac0b77206c6a49c569376c5a96daa7edea6bc1bd5cfd
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
