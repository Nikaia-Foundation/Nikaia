Result: partial
Files: crates/nikaia/tests/it/type_rules.rs
Commit: it: two type_rules programs break their rule with insert, which the prover does not follow
Body: cargo test --test it is fixed (a2cb4dc8): batch E's prover follows a field of self through push and pop, so both programs were refused at build (NK1207) before the run time stop they test. perfgate check.gate stays red: 1076876998 against 1030274712 instructions for check --bounds benches/compile/gate.frozen, per token +2.08 % over the 2 % line. The baseline was counted before batch E and before 2d37359c40 changed gate.frozen; the HTTP lane alone (e1c91446) was not red on it, and the HTTP lane's std.contracts growth cannot explain 46 M (the whole std ledger load is 30 M). No single hotspot found in the callgrind profile, and no baseline was touched.
Fixes: none
Pushed: local a2cb4dc8
Tests: cargo test --test it -- type_rules:: 12 passed; check.gate counted again here with callgrind, 1082532286 (red)
Gate: red
Deviation: none
Found: none
Needs: owner decision on check.gate's 4.5 % more instructions after batch E: a new figure in benches/perf.baseline, or an issue to take the cost out of the checker
Changelog: none
Issue: complete
Owner: check.gate counts 4.5 % more instructions on the merged head (1076876998 against 1030274712; per token +2.08 %, limit 2 %), from batch E's stronger prover and its changed frozen input: may its baseline in benches/perf.baseline be raised?
Comment: none
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
