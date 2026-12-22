Result: done
Files: crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved 
Commit: Guard the batch's new unchecked sites so the unproved ledger falls to 998/1006
Body: Guards where values arrive in check_binds, check_core_leaves, check_simd (frame writes go through lanes_at_most_set, which copies the frame), emit_function, emit_stmt (saturating_sub under a condition that already holds step in 0..=length) and keeps; behaviour unchanged.
Pushed: local a4266dbb915096cd8580a224d520bf5abe3a4b92
Tests: unproved.nika --check current (compiler index 998, overflow 1006); tests/compiler --filter simd, lane, kani, lambda, receiver, array green; pre-push green (expectations 990); clippy green.
Gate: green
Deviation: The driver's short checks after the unproved step (bounds tests, perfgate digests and rows) were not run here; the driver runs them.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: The unproved check takes about 4 minutes per try and lists no per-site difference against the ledger; lower-std after these edits took about 20 minutes, so two tries for one emit_stmt site cost most of the run.
Disk freed: none
Reviewed: ddf3f379cc1c0d9a24a07d6fc7850ff64cf4532606c15ce64338633586fa916c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
