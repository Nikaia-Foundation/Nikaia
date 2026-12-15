Result: done
Files: tests/compiler/tests/an_optional_map_field_of_a_let_over_a_place_is_copied_with_a_question_mark.nika tests/compiler/tests/an_optional_map_field_of_a_let_over_a_place_is_copied_with_a_question_mark.stderr tests/compiler/tests/following_the_copy_help_on_an_optional_map_field_compiles.nika tests/compiler/tests/following_the_copy_help_on_an_optional_map_field_compiles.stdout
Commit: NK2106's copy help on an optional map field through a `let` over a place: two tests
Body: The help was already fixed on develop by "NK2106's help copies an optional part as `p.b?.clone()`" (Fixes #2598, check_values.nika `a_part_of_a_loan_handed_over` through `a_copy_said`); HEAD prints `allow.packages?.clone()` for the issue's probe. This commit adds the issue's two tests: the probe's `.stderr` with the `?.clone()` help, and the help followed, which runs and prints `serde=1`.
Fixes: #3608
Pushed: local 5051100030c20cd89a57c551d2818b0451cfe05d
Tests: both new tests pass under `nikaia test --filter` on $NIKAIA_OLD (HEAD 0344187943); no fails-before run: the fix landed before this run and no binary from before b401f9a139 exists; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the help is built in check_values.nika `a_part_of_a_loan_handed_over`, already fixed under #2598 before this issue was filed against an older binary; the issue duplicates #2598
Friction: none
Disk freed: none (target/nikaia-project-tests 817M, / 7.0G free, no new entry over 100 MB)
Reviewed: 57e80f5aeee19d0489044e6b141ac25f405edb491385f81a77f3930d300dade3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
