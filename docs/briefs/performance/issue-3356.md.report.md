Result: done
Files: crates/nikaia-std/src/runtime/target.nika crates/nikaia-std/src/runtime/lowered/target.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/target.rs crates/nikaia-std/std.contracts tests/compiler/tests/target_has_answers_each_named_level_at_build_time.nika tests/compiler/tests/target_has_answers_each_named_level_at_build_time.stdout benches/game/reverse-complement/speed.nika
Commit: target::Instruction::ByteLookup; reverse-complement for speed takes the vector path only where the level has it
Body: New target::Instruction::ByteLookup (a 16-byte lookup by run-time indices, ADR-377 D10's lookup): level_has true from x86-64-v2 up (runtime/target.nika); target.rs answers cfg!(target_feature = "ssse3") on x86-64 and true on AArch64, is_x86_feature_detected!("ssse3") for native (platform primitive, ADR-platform-layer-v1, Rust added: 5 lines in crates/nikaia-std/src/target.rs, for #557 / #125); std.contracts variant added. speed.nika asks `comptime BYTE_LOOKUP` and guards the 16-letter loop with it, so at x86-64 every letter goes through the 256-byte table as before 94192f6ec (ADR-371 D6); the constant folds the vector path away. Counted by hand on game.nika's input and unit (25,000,000 letters), checks off, callgrind: x86-64 266,085,725 Ir = 10.64 a letter (the pre-vector program 3449d8ae0 built today: 266,085,061, the same), x86-64-v3 203,564,708 = 8.14; md5 ce5a95c777fd3fe04a62294e69b231e9 at both; nm shows no std_detect symbol in either binary.
Fixes: #3356
Pushed: local b3b7612258b4dbe9bfa000eebded9e87aa098152
Tests: target_has_answers_each_named_level_at_build_time ok (byte lookup false at x86-64, true at v2, v3, v4); cargo test -p nikaia-std --lib target:: runs 0 tests (the old unit test moved to the program test, #2082); clippy; pre-push; lower-std fixpoint clean
Gate: green
Deviation: To build 6 (game.nika / bench history) counted by hand with game.nika's work dir, input and unit instead of a full game.nika run; the history row is the driver's daily run
Found: none
Needs: none
Changelog: target::has(target::Instruction::ByteLookup) answers whether the CPU level has a 16-byte run-time lookup (pshufb from x86-64-v2, tbl on AArch64). reverse-complement for speed uses it: at the baseline x86-64 it counts 10.6 instructions a letter again (was 20.7), 8.1 at x86-64-v3.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: my scratch binaries and callgrind files under target/game-bench; target/nikaia-project-tests 3.0G, 9.2G free on /
Reviewed: ebcfd349113b0fb74741cb9e30d8d376c5ad01bd0236065f7126c0f1e8583454
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
