Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_out.nika crates/nikaia-compiler/src/emit_state.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_out.rs crates/nikaia-compiler/src/lowered/emit_state.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/table.rs  tests/compiler/tests/a_proved_operation_inside_unsafe_opens_no_second_unsafe.nika tests/compiler/tests/a_proved_operation_inside_unsafe_opens_no_second_unsafe.stdout
Commit: A proved operation inside the program's own unsafe opens no second unsafe, across the emitter's buffers
Body: EmitWalk.in_program_unsafe counts the program's own unsafe blocks (raised in emit_expr's Expr::Unsafe arm, not for a block of checked assumes only); EmitOut.open_unsafe/close_unsafe take it as `outer` and write no `unsafe { }` while it is above zero; the walk follows into every buffer the emitter makes, which the buffer's own unsafe_depth did not. std's runtime table.rs re-lowers without its nested unsafe blocks. Test lowers the issue's probe and #3645's: 8 unsafe blocks before, 2 (the program's) after.
Fixes: #3628
Pushed: local 8568b3400fcda014333aab7f48f180b59bec195e
Tests: new a_proved_operation_inside_unsafe_opens_no_second_unsafe (both settings) fails on the unfixed compiler ("8 unsafe, 6 proven" vs "2 unsafe, 6 proven"), passes fixed; a_proved_read_in_a_proved_index_is_one_unsafe, a_proved_check_at_off_is_the_language_check, a_tools_raw_to_address_finds_its_trait, a_wrong_proof_at_off_stops_naming_the_compiler, raw_pointer (29), a_raw (52), a_let_mut_cut_of_a_computed_pointer, a_c_function_keeps_a_buffer green; it assume:: blocks_in_expressions:: bounds_checks:: foreign_pointers:: prove_through_loops:: foreign_declarations:: 74 passed; lower-std fixpoint, clippy, fmt, pre-push (expectations 947) green
Gate: green
Deviation: the test counts `unsafe {` in the lowered Rust instead of failing on rustc's warning: since 56c9edfcf (2026-12-12, after the issue was filed) every crate root allows unused_unsafe (ADR-pointers-v1 D2), so the warning no longer shows and a stdout-only test passed unfixed
Found: none
Needs: none
Changelog: A proved operation inside a program's own `unsafe` block no longer writes a second `unsafe` around itself in the generated Rust (#3628, #3645).
Issue: wrong I3: "Today: rustc warns" no longer held at HEAD, the crate-level allow(unused_unsafe) of 56c9edfcf hides it, so Done when held before the fix and the test had to count the emitted blocks
Owner: none
Comment: none
Friction: nikaia fmt of emit_core_calls/emit_core_flow/emit_core_reads/emit_expr.nika at HEAD rewrote about 1200 unrelated lines (multi-line `&&` conditions re-indented), so those files are not in fmt's current style; I kept HEAD's formatting and committed only my lines
Disk freed: none (project-tests cache 754M, disk 43G free)
Reviewed: fad5d668801d65ea956acbaa7d5632086597585045945d04b2b385ef8929ea0d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
