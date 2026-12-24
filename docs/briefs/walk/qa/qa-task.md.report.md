Result: done
Files: crates/nikaia-compiler/src/check_steps.nika crates/nikaia-compiler/src/lowered/check_steps.rs crates/nikaia-compiler/src/lowered.rs
Commit: Guard the three checks of `check_steps.nika` the prover does not prove
Body: The unproved ratchet was red (compiler index 980, ledger 978; overflow 999, ledger 998) from 7e3e6d2376 (#5021): `check_steps_leave` now returns on a step outside the walk, and the visit count is `saturating_add(1)`. No ledger changed.
Pushed: local c2ef7bdc19998a00882c7dce5b4baaba656392b5
Tests: unproved.nika --check current in all three packages (978/998); check_walk, the_lambda_after_async_has_its_own_place, check_constructs, races_report* pass under both settings; lower-std at its fixpoint; cargo fmt, clippy, pre-push green (expectations 1090)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: ed56c48d0a1de5255384d48ee90f9702391c640e092d507aa598af19720bf047
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
