Result: done
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_binding_named_like_a_function_keeps_its_derived_claim.bounds
Commit: check: the lambda value's span without an unproved index, and the bounds report's third operation recorded
Body: Red step 1: since 5d6bd1426a an annotated collect types the lambda's `pick + pick` as i64, so `--bounds` lists that checked addition; the expectation gains its line. Red step 2: 7d4281446e added `body.stmts[body.stmts.len() - 1]` in open_lambda_value, one unproved index over the ledger; now `body.stmts.last()`.
Pushed: local dd281101e8d5d0eb9eaa0267dbb94919bb2b3c63
Tests: a_binding_named_like_a_function_keeps (both settings), lambda_whose_value, lambda_literal_past green; unproved.nika --check current; clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (project-tests cache 3.5G, 17G free)
Reviewed: 61c8290156f1b1647e93debd75f85091555e0659a32dac11e4502ce603d5602c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
