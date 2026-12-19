Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/check_walked.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_item.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_walked.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_method_comptime_parameter_is_bound_by_its_copy.nika tests/compiler/tests/a_method_comptime_parameter_is_bound_by_its_copy.stdout
Commit: A method's comptime and comptime? parameters are bound by a copy of the method
Part: #4115
Changelog: A method's comptime and comptime? parameters now get one copy per build-time argument, like a function's (before: broken Rust, NK1343)
Reviewed: 355548e037259395fbc056356a688856f5ccf1a6a6368ea701b9dfe6f4f6bd5c
Pushed: local b590d96fa3db25290344b33a64110338b37c6602
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhh5STUvMhR6eYrPtmJ
