Result: done
Files: none
Commit: none
Body: The Found already passes on develop (3f50b79dd): commit "checker: a catch fallback of `()` where the value is used is refused (NK1103)" (4e47f10a7, under #3127) refuses `let k = async(within: 20.millis()) { async fails(5)  fails(1) } catch { println("caught") }` with NK1103 "This `catch` hands back `()`, but the value it guards is `i64`" (Part I 7.1), and its test tests/compiler/tests/a_catch_fallback_of_another_type_on_an_async_block_is_refused.nika pins exactly this probe (function `within`) plus the plain, race and call forms; no new test or commit needed.
Fixes: none
Pushed: none
Tests: target/fast/nikaia test --both-settings --project tests/compiler --filter a_catch_fallback_of_another_type_on_an_async_block_is_refused: 1 passed (binary fresh against HEAD 3f50b79dd)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #3122 Already fixed on develop by "checker: a catch fallback of `()` where the value is used is refused (NK1103)" (4e47f10a7, under #3127); the probe now draws NK1103 per Part I 7.1 and tests/compiler/tests/a_catch_fallback_of_another_type_on_an_async_block_is_refused.nika pins it (its `within` function is this issue's probe). Can be closed as a duplicate of #3127.
Friction: scripts/probe.nika --file refuses a scratchpad path ("not a relative path below the working directory"), while the facts say probes live in the scratchpad.
Disk freed: none; target/nikaia-project-tests 2.7G, / 7.3G free (82% used); no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: accepted; already fixed by 4e47f10a7 (under #3127), issue closed as duplicate with comment.
