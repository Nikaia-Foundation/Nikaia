Result: done
Files: crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_references.rs tests/compiler/tests/an_arm_returning_a_moving_field_takes_the_part.nika tests/compiler/tests/an_arm_returning_a_moving_field_takes_the_part.stdout
Commit: check: an arm that returns a field that moves takes the part it bound
Body: A second defect in the same area, met on the way: `i => return i.value` over an owned parameter bound `ref i` and ended in NK1343 ("cannot move out of `i.value`"), or in NK1131 where the parameter had a field of the same name that copies, since `check_gives_back_parts` read only the field an arm ends in. It now reads the arm's `return`s too. The issue's own program and its two-statement form are the commit before this one (step 1, `keeps.nika`).
Fixes: #4600
Gate: green
Changelog: An arm that reads a number off the part it binds (`next => next.value`) lends the parameter instead of taking it, and an arm that returns a field that moves (`i => return i.value`) takes the part.
Reviewed: 640d2e8f38f270523f7d689bbbadfd94191d117a9c7f8c09732987eb4fecde2d
Pushed: local 33ecb6cfe1b8311bb43aab8ffc3c0684c07f3951
Tests: both new programs pass at both settings and fail on $NIKAIA_OLD (NK2105; NK1131); the issue's program prints `1 2` and the two-statement form `2`, `1`. `nikaia test --both-settings --filter`: keeps 205 and lends 52 green (step 1 only), return 89 and match 105 green (both steps), arm 101 green and 1 red: a_let_over_arms_of_a_lent_param_and_a_made_value_is_the_view, red on $NIKAIA_OLD too, the known defect of #4427. clippy and `cargo fmt --check` clean, full pre-push green on step 2 (expectations 994 tests); on step 1 alone only fmt, adr-refs, version and warnings ran.
Deviation: none
Found: none
Needs: none
Issue: complete
Friction: pre-push's `expectations` step runs past 20 minutes, so a foreground or default-timeout background run is stopped before it ends; test runs rewrite the `toolchain` line of tests/compiler/nikaia.lock and examples/http/nikaia.lock (rustc 1.97.0 to 1.100.1), which had to be restored by hand.
Disk freed: none (no target/nikaia-project-tests on disk, 52G free)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
