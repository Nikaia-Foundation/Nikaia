Result: done
Files: tests/compiler/tests/a_kept_text_parameter_is_proved_once.nika tests/compiler/tests/a_kept_text_parameter_is_proved_once.stdout
Commit: tests: a unit whose String parameter keeps moves in is proved once, by the ledger (ADR-prover-loops-v1 D16)
Body: The Found's probe already hands over on develop (19a76a905): `NIKAIA_PROVER_COUNTS=1 nikaia lower --no-cache scripts/drive.nika` prints `1 units walked through loops`, and so does a package with `fn short(sha: String) -> String throws` (a `while i < sha.len()` loop, `return sha`) whose result `main` stores in `Held { sha: short(s) }` (lowered `fn short(sha: String)`, so keeps moved it in). Fixed by 65d0d3faf "bounds: the lowering takes the ledger's proof where a String parameter keeps moves in, since std reads every String method as its str twin" (Fixes #3114, the same run that filed this Found): question_of hashes a String receiver as str where text_twins_alike holds. The new test pins it: it lowers that package and expects 1 unit walked. The decision's reorder (prove after infer_keeps) is not built: its Done when already holds, and the reorder needs panics after keeps plus another check_units pass (the cost #3817 had to cut back), so it would not change the outcome.
Fixes: #3116
Tests: new a_kept_text_parameter_is_proved_once green under `nikaia test --both-settings`; failed before: with `let alike = false && text_twins_alike(ledgers)` in bounds.rs (build, test, restored, rebuilt) it printed `2 units walked through loops`; a_view_of_a_kept_text_parameter_suggests_a_copy green; pre-push green
Gate: green
Deviation: the supervisor's decision (the ledger proves after infer_keeps) is not built: 65d0d3faf already makes the hand-over hit on units with keeps, which is the decision's Done when
Found: none
Needs: none
Changelog: none
Issue: wrong I13: the Found was filed by the run whose own commit (65d0d3faf, #3114) already closed it by the first of the two options the Found named, so the probe passed on develop before the decision
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, 6.3G free on /, no new entry over 100 MB)
Reviewed: 4cf181f5c0b6d6871e1d4f827e1285db474391adc87252d3eeb0969a96f20eec
Pushed: local b5501f6b85ed79f4944d8a3ea72026f511651b00
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-14: auto-accepted (Result/Deviation as written)
