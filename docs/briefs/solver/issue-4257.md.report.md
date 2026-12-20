Result: done
Files: packages/logic/src/logic_lia.nika packages/logic/nikaia.proofs packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/tests/known/a_referendum_net_past_the_bounds_budget_is_proved.nika packages/logic/tests/known/a_referendum_net_past_the_bounds_budget_is_proved.stdout packages/logic/tests/a_referendum_net_past_the_bounds_budget_is_proved.nika packages/logic/tests/a_referendum_net_past_the_bounds_budget_is_proved.stdout
Commit: logic: Fourier-Motzkin's bounds cap is the budget or four times the case's own bounds, so the Referendum nets past 590 voters are proved
Body: Probe: the Found's N-voter net (generated per its text) on the pinned rod: HEAD N=500 proved, N=600/700/1000 `unknown (bounds)`, and SMPT's Referendum-PT-1000-RC-00 `unknown (bounds)` too (the Found's "HEAD proved it through its column order" does not hold on HEAD's rod). Traced cause (a temporary trace in lg_eliminate, N=700): the elimination starts from 2105 bounds, rounds of 2 up x 4 down grow it by 2 each to about 3500, then one round of 1400 x 2 makes 2800 and passes the fixed 4096 of lg_budget().bounds; the peak is about 7N for 3N own, so a fixed cap refuses every N past about 590. Fix: lg_contradictory_at computes the cap once with lg_bounds_limit (the budget, or 4 x the case's own bounds where that is more) and lg_eliminate takes it as `limit`. After: all 16 SMPT Referendum files and the generated 600/700/1000 nets proved or refuted, none wrong (rod, 2026-12-20); Referendum-PT-1000-RC-00 11.1 s vs HEAD's 7.7 s to give up.
Fixes: #4257
Pushed: local f3115091133ae62a2ab2b681f5e387cb13c3d460
Tests: known test failed on the unfixed tree (`line 1 expected proved, got unknown`), moved into tests/ by `nikaia test --known` with the fix; `nikaia test` in packages/logic (pinned compiler 011d800b): 116 passed, 0 failed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: an elimination may hold four times the case's own bounds where that passes the 4096 budget, so SMPT's Referendum nets of 600 to 1000 voters are proved instead of answered `unknown (bounds)`.
Issue: wrong I7: the Found's claim that HEAD proved the real Referendum-PT-1000-RC file holds no longer: HEAD's rod answers it `unknown (bounds)` too; the suspected cause (the FM cap) was right, the peak is a growth to about 7N bounds, not 3N rows
Owner: none
Comment: none
Friction: `nikaia test --known` moves a passing known test at once, so the fails-before run needed the fix taken out of the file by hand (git apply -R of my own diff)
Disk freed: target/s4257* probe files removed; target/nikaia-project-tests 569M, / 42G free
Reviewed: b22c4852b9b95b294f269b4832bc7b4af4feeb51a750718486665171becfea83
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
