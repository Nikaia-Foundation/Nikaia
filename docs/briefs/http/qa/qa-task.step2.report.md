Result: done
Files: crates/nikaia/tests/it/proofs_file.rs
Commit: tests: the proofs-file probe asks the solver again
Body: The bounds walk now settles n + 1 by a precondition proved at the call, so nikaia.proofs held no entry; the probe is arithmetic over two asserted parameters.
Pushed: local 631af4a7f9170cbb93bbbc4de6d78c5c4c38b8bf
Tests: the failing it tests and the logic test pass; it lib 35, test --std 275, lowered_digest, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 2984680359d71d73dab8f24d37a1777e46820801617fb7402571a8f40134cdf9
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
