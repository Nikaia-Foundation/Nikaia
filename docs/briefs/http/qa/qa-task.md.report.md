Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: compiler: guard the unproved checks the HTTP lane added
Body: scripts/unproved.nika --check was red (index 984 against 978, overflow 1002 against 998). The nine new sites came from 5722759b, abf2d7fe and 51c9bb4a and are guarded where the values arrive; no ledger is raised and behaviour is unchanged for valid input.
Pushed: local c18767b0814e16af0356e10c3090dfd7d54338d3
Tests: unproved.nika --check current (index 978, overflow 998); tests/compiler --both-settings filters listed 5, walk 110, function_ 129, fields 27 passed; lower-std, fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none (target/nikaia-project-tests 4.5G, 30G free)
Reviewed: bf4f5c2dcdd6b7779dcbf2c81b054969ef38956c00b64d7fee681a8aa56c0559
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
