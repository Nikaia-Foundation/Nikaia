Result: done
Files: tests/compiler/tests/a_call_into_a_file_after_main_is_held_to_its_precondition.nika tests/compiler/tests/a_call_into_a_file_after_main_is_held_to_its_precondition.stdout
Commit: tests: a call into a package file lowered after main is refuted at the callee's precondition
Body: The Found's probe (package ptwo, src/lib_part.nika `need` with `assert(n >= 1)`, main `println(need(0))`) already gives NK1207 at the call on develop (binary of 6d8ce303f), also with the callee file renamed zpart.nika so it sorts after main.nika. Fixed by "A call into another file of the package is held to the callee's precondition" (9f29f6a7b, the fix for #3272: step ledger_requires in ledger_items.nika writes each function's published requires before the prover walks a package of several files), whose test covers the callee file sorting before main. This commit pins the issue's exact probe in the other file order (ADR-269 D5, D18).
Fixes: #3264
Pushed: local 2ea1900801060f900baac1ef0a53d5a5d060d6b5
Tests: new test a_call_into_a_file_after_main_is_held_to_its_precondition green under --both-settings on $NIKAIA_OLD (6d8ce303f); no fails-before run, since target/bins keeps no binary from before 9f29f6a7b and a second build target is not allowed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (cache 1.9G, / 7.6G free, no new entry over 100 MB)
Reviewed: 4e1524f0ec4a2c475474ff0b3865da8167a7d9673d0d44745eaccf91605df0c1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
