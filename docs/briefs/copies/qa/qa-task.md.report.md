Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/fix.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/fix.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The copies lane's twelve counters are saturating, so the compiler adds no unproved check
Body: NK1350's mention and file counts and `nikaia fix`'s offsets added 12 unproved overflow sites (965 against the ledger's 953); they use `saturating_add`/`saturating_sub`, as bounds_height.nika's counters do. A second commit respells a test's `0..2` as `0..<3` for range_spelling.
Pushed: local cc5b19f9543525e53c9910e2c6ad7d5ede4f8a81
Tests: unproved --check compiler: current (overflow 953); it range_spelling:: 6/6; tests/compiler --filter copy 103, copies 28, handed 250, _fix 17, fix_ 25, all passed; clippy, warnings, pre-push green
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
Reviewed: a6f9394e6c145605264f860e29b442e4f99c80a2f78f496078556baeaaa6dd1f
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDszPZR54iygcv7nMH6
