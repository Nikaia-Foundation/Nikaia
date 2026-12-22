Result: done
Files: crates/nikaia-compiler/src/fold_bound.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved
Commit: fold_bound: callees and their given ranges walked as pairs, no given[i] index (unproved.nika --check red)
Body: 305fa1d35d added two unproved index sites (given[i], Expr::Call and method arms); the two parallel Vecs are now one Vec of (callee, given) pairs iterated by pattern. Ledger refreshed (overflow 1006 -> 1005 from the earlier guard commit).
Pushed: local ee8311fe2aae2de5bc1c4b43d21d07bc00f97114
Tests: unproved.nika --check current (index 1004); nikaia test --filter fold in tests/compiler 17 ok; lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: unproved.nika --check takes about 4 minutes, past the tool timeout
Disk freed: none
Reviewed: d03b2785d82f1e987a806219bfa884884977f1c1de244508d150b117deb2bfa5
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
