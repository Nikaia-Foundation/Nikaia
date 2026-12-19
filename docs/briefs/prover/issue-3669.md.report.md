Result: done
Files: crates/nikaia-compiler/src/bounds_body.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_body.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_place_handed_to_address_mut_in_a_lambda_or_a_branch_is_known_of_no_more.nika tests/compiler/tests/a_place_handed_to_address_mut_in_a_lambda_or_a_branch_is_known_of_no_more.stderr tests/compiler/tests/a_place_handed_to_address_mut_is_known_of_no_more.stderr
Commit: A place handed to raw::address_mut in a lambda, a branch or a loop is known of no more (ADR-prover-walk-v1 D16)
Body: prover_pointed_here now also scans lambda bodies (a lambda's places end where it is made); bounds_body's Ask::Assigned counts a hand-over's root and path as assigned and Ask::Changes counts it as a length change, so branch and unsafe joins, loop records and the invariant search see it (prover_a_pointer_hand_over moved to bounds_body.nika). Unsound before beyond the lambda: an `if` or a `while`/`for` turn holding the hand-over also kept `buf.len() >= 3` past its join. A `mut` list a body hands over takes no length precondition any more (as a body that `clear`s it, #3010), so the old test's head assert at line 8 is now refused too. WALK_VERSION 3.4 -> 4.0 (proves less).
Fixes: #3669
Tests: new a_place_handed_to_address_mut_in_a_lambda_or_a_branch_is_known_of_no_more (.stderr, 8 len asserts unproved; on $NIKAIA_OLD all 8 were proved and only the sort case refused); a_place_handed_to_address_mut_is_known_of_no_more re-recorded (+2 refusals); every tests/compiler test using raw:: (73) passed; pre-push green incl. expectations (929 tests), walk-version, lowered-digest; clippy -p nikaia-compiler clean
Gate: green
Deviation: the issue's `buf[0] == 1` case is not in the test: the prover does not read element comparisons at all ("not a comparison of whole numbers the prover reads"), before or after; whole numbers handed to address_mut are already not followed (`n` "not a whole number the prover reads")
Found: none
Needs: none
Changelog: A place handed to `raw::address_mut` inside a lambda, a branch or a loop's turn is known of no more past it: the prover no longer keeps a fact about it through the join or the loop (ADR-prover-walk-v1 D16, #3669).
Issue: broke I5: the issue's probe was prose only (no snippet with its output), and it missed that a branch or a loop holding the hand-over was unsound too
Owner: none
Comment: none
Friction: nikaia fmt on prover_walk.nika and bounds_body.nika rewrites ~400 lines that are not in its style on HEAD, so I kept my lines in its style by hand
Disk freed: none (target/nikaia-project-tests 447M, / 50G free, no new entry over 100 MB)
Reviewed: fd99c0f44c3c33d0c45fd4145c4877372cac27b09ae8744e03f2f999354042f7
Pushed: local e1735aebcb4680e00835d12fc5fbc12d31af0975
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-18: auto-accepted (Result/Deviation as written)
