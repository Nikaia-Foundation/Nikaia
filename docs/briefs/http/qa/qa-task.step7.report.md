Result: partial
Files: crates/nikaia/tests/it/type_rules.rs
Commit: it: two type_rules programs break their rule with insert, which the prover does not follow
Body: Batch E's prover follows a field of self through push and pop, so both programs were refused at build (NK1207) before the run time stop they test; as 7110a720ea did for the compiler test.
Pushed: local a2cb4dc8c1ed2ffe29e60df604294d51e3361501
Tests: cargo test --test it -- type_rules:: 12 passed
Gate: red
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: 000579fe4c23f25ba1004db26858c39d5b8128ecb1fe31e138114dd1f2b014f2
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
