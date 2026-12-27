Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/lowered/check_core_flow.rs tests/compiler/tests/an_arm_naming_one_of_several_errors_has_that_error.nika tests/compiler/tests/an_arm_naming_one_of_several_errors_has_that_error.stdout
Commit: In a `catch` arm that names one of several errors, `error` is that error
Body: `ParseError => error.offset()` drew NK1171 where more than one error could arrive, although the message's own help says to call the method in that arm and the lowering already opens `error` as the member there. `check_core_flow_arm` now gives `error` the arm's member type for the guard and the body and sets it back after. An arm that binds parts (`E { n }`) keeps `error` as one of several, since the parts are taken out of it. `nikaia fmt` also re-indents the unformatted places HEAD's file had.
Part: #4785
Tests: an_arm_naming_one_of_several_errors_has_that_error (both settings; NK1171 and NK1107 on the old compiler); filters catch, error, parse_error, grammar
Gate: green
Changelog: A `catch` arm that names one of several errors reaches that error's own fields and methods
Reviewed: 10951d81faba34afa482455757a260b051792471dd846472fe928edc24f7c96f
Pushed: local 3de052d8b377c2679bd55969a47c6c67782f353d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
