Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ty.rs tests/compiler/tests/a_catch_whose_every_arm_leaves_fits_an_open_number.nika tests/compiler/tests/a_catch_whose_every_arm_leaves_fits_an_open_number.stdout tests/compiler/tests/known/a_catch_whose_every_arm_leaves_fits_an_open_number.nika tests/compiler/tests/known/a_catch_whose_every_arm_leaves_fits_an_open_number.stdout
Commit: Checker: a jump fits a number whose type is still open, so a catch whose every arm leaves is taken
Body: `Ty::fits` (ty.nika) asked whether the expected type is an open integer before it asked whether the value is `never`, so a `catch` whose handler is a `match` of jumps drew NK1103 beside `let mut total = 0 ... total`. A jump fits every type (Part I 7.1, ADR-276 D20): that is now asked first. The issue's probe gave NK1103 and prints -2; so do arms that `break` or `continue`, a `match` written in the handler, and a `let n: i32` around it.
Fixes: #5255
Tests: the new program failed with NK1103 on the compiler of HEAD (nikaia test --known) and passes in both settings; --filter catch 87 passed, --filter never 29 passed; expectations 1155 green; second lower-std left the lowered files unchanged after the build; clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `catch` whose every arm returns, breaks or continues is no longer refused (NK1103) where the guarded block ends in a number whose type its use has not decided yet
Issue: wrong I7: the cause is not the end of the catch check in check_core_flow.nika; `value.fits(answers)` there already takes `never`, but `Ty::fits` in ty.nika asked `expected.is_open_integer()` before `self.is_never()`
Friction: none
Disk freed: none; nikaia-project-tests 3.1G, / 17G free, no new entry over 100 MB
Reviewed: c4ba65877e1c6c2b1f765f37620df3af81d6254fc4844218ab30891121159ffb
Pushed: local c0cb88a5b2b03aa3986190151a18c438fa329331
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
