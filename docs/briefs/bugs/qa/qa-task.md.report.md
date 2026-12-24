Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/view_changes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: stored_arguments, vc_kept_by: compare parameter positions before the method's offset, so unproved.nika --check is current again
Body: 258375e0d6 subtracted `first` from parameter_index before guarding, which grew the compiler's unproved checks (index 992/985, overflow 1011/1004). The raw positions are now checked against `first` and reused instead of adding it back. Behaviour is unchanged.
Pushed: local c86f9fe9dabcc9e03517f41881e0139ac62cd046
Tests: unproved.nika --check current (985, 1004); nikaia test --both-settings --filter views_ 116 passed; clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: 22f9b03f18aaf5eee2342da816291c74ef437a61beba59f545d27a88dbaed9d3
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
