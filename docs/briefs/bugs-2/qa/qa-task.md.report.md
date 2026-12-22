Result: done
Files: crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved 
Commit: compiler: guard the new unproved sites where their values arrive, ledger written lower
Body: The ratchet grew by sites the merged lanes added; each is guarded (a get, a range test, a typed let, a one-frame helper for the list of lists) with no behaviour change. Ledger now index 998, overflow 1006.
Pushed: local 4624297c145160ace550b769fbdc3aaabb25a35a
Tests: unproved --check current after --refresh; compiler --filter simd 34, kani_mode 10, shadow 2, short_copy_loop 1, lambda 102 ok; clippy; pre-push green
Gate: green
Deviation: the short checks' steps after unproved (if any) were not run here
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: an unannotated `let step = match ...` stays unread by the walk (#1053) while `let step: i64 = match ...` proves; the full-package unproved check takes about 5 minutes a try
Disk freed: 2.7G cache, 36G free
Reviewed: 33d2caa8933f2a3ebf46435bebefc0f2da0910045c4b85c7f9a0a2549a8c349c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
