Result: done
Files: crates/nikaia-compiler/src/grammar_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The index of a generic copy's source item is guarded where it arrives
Body: 2f3e0a8e10 added `out[place]` in grammar_types.nika, `place` read from a map, which the unproved ratchet counted (compiler index 987, ledger 986); a range guard proves it.
Pushed: local aeea986470c0164f1a70a5b26c29a4b76c7722a7
Tests: unproved.nika --check current (index 986); tests/compiler --filter grammar --both-settings 152 passed; clippy clean; pre-push green
Gate: green
Deviation: no new test: the unproved ratchet is the check, and it was red without the guard
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 1b05bec377063d5d438047260a91826998e8441bf49cd1d7826c9ee2c4e8f037
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
