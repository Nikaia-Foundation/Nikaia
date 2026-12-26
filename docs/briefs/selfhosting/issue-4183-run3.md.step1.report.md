Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/optional_chain_position.nika tests/compiler/tests/optional_chain_position.stdout
Commit: A sequence's position through `?.` is an i64 (Part I 2.2)
Body: `xs?.iter()?.position(…)` and `?.enumerate()` lowered to `Option<usize>` (NK1343): the checker marked a `?.` walk counted only for `count`, the emitter's cast read only a written receiver, and the `match` bound the walk without `mut`; met moving contracts/throws.rs (#4183).
Part: #4183
Tests: tests/compiler optional_chain_position --both-settings ok (NK1343 on the unfixed binary, both shapes); pre-push: let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it red, as with HEAD 708796da5 binary
Changelog: `xs?.iter()?.position(…)` and `?.enumerate()` give an `i64` position, as the plain call does.
Reviewed: a6110c796566d02e4dd4dbdefb0218d58e39e348739634e7237e58c143e87d60
Pushed: local 6379ce2b161019c92ebc4309c4498caf4e71c957
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
