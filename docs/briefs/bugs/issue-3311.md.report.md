Result: done
Files: tests/compiler/tests/a_list_made_with_one_element_keeps_its_length_past_a_loop_left_by_break.nika tests/compiler/tests/a_list_made_with_one_element_keeps_its_length_past_a_loop_left_by_break.stdout tests/compiler/tests/a_list_made_with_one_element_keeps_its_length_past_a_loop_left_by_break.bounds
Commit: Pin a list made with one element keeping its length past a loop left by break (the shape of sv_sat's analyze)
Body: Already fixed on develop: `packages/logic/src/sv_sat.nika:525` `lits[0]` is proved by `nikaia check --bounds src/sv_sat.nika` (in packages/logic); `--bounds-trace 525` shows `goal 0 >= 0 && 0 < lits.len(): proved` with `lits.len() >= 1` as the 1 connected fact of 36 held, which the issue's trace lacked. Most likely fixed by "Bounds: a fact held again takes one place, a fact of the goal's names is nearest, every batch is given the index rules" (the fix for #3259): bounding_nearest puts a fact of only the goal's names at distance 0, ahead of the free length facts that crowded it out. The new test is a reduced copy of `analyze` (ten list fields, `while true` with `break`, inner loop pushes) whose .bounds pins `lits[0]` proved.
Fixes: #3311
Tests: new test green on target/fast/nikaia (ff3a66a0c) with --both-settings; pre-push green
Gate: green
Deviation: fails-before not run: no binary older than 2026-12-07 exists in target/bins and a build of 73e19c879^ would need a second target/; the fixing commit is named from the trace, not bisected
Found: none
Needs: none
Changelog: none
Issue: broke I13: the Found's probe passed on develop already, since 73e19c879 landed a day after the run of #3284 that wrote it; the site count (199) was a count sorted by kind, not a defect
Friction: none
Disk freed: none (target/nikaia-project-tests 1.2G, / 9.3G free, no new cache entry over 100 MB)
Reviewed: bf68c2fbd14524aa6cdbeaa003f23b8e5248af34f0cadef126a65da8d25875b9
Pushed: local e5a8238543a75f134a64d3652bc097ca7e8f9552
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-07: auto-accepted (Result/Deviation as written)
