Result: done
Body: The Found's probe already passes on develop (94dae8737): `nikaia run --unproved-claims=warn` on it prints 3 with only the NK1300 warning, and with `let s = ""` it stops at run time with "precondition of `need`: `n >= 1` / n is 0" (exit 101), as ADR-380 D2 says it should. The fix is "A warned precondition over a call argument is checked at the callee's checked entry" (3b5858c7a, Fixes #3273): `precondition_call` in prover_state.nika stops making `CallReach::Checked` of a goal that reads `result@N`. "A function with a precondition is emitted once" (57358f13b, Fixes #3254) later moved that check to the caller. #3273 is the same defect as #3265, filed twice from the issue-3254 run. Its test, tests/compiler/tests/a_warned_claim_over_a_call_argument_runs.nika, already pins this exact probe (both inputs), so nothing new was committed (I13).
Pushed: none
Tests: nikaia test --filter a_warned_claim_over_a_call_argument_runs (tests/compiler) ok; probe run by hand with both inputs, as in Body
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I13: a duplicate of #3273, which "A warned precondition over a call argument is checked at the callee's checked entry" (3b5858c7a) fixed with a test of this exact probe before this issue was queued; the driver filed one Found of the issue-3254 run as two issues
Owner: none
Comment: #3265 Already fixed on develop by "A warned precondition over a call argument is checked at the callee's checked entry" (3b5858c7a, Fixes #3273, the same defect). The probe prints 3 under `--unproved-claims=warn`, and with an empty text it stops at the precondition. tests/compiler/tests/a_warned_claim_over_a_call_argument_runs.nika pins it. Close as a duplicate of #3273.
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, / 8.1G free, no new cache entry over 100 MB)
Supervisor: 2026-12-07: accepted; #3265 closed as a duplicate of #3273.
