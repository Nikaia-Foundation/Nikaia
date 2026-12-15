Result: done
Files: crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_proved_compound_assignment_to_a_mut_parameter_writes_through.nika tests/compiler/tests/a_proved_compound_assignment_to_a_mut_parameter_writes_through.stdout
Commit: emit: a proved compound assignment to a mut parameter writes through
Body: `fn counted(mut x: u32) -> u32 { while x > 3 { x -= 1 } return x }` drew NK1343 (rustc mismatched types): emit_stmt_assign_proven wrote `x = proven::sub::<u32>(*x, 1)` for the `&mut u32` below; it now writes `*x`, as the unproved assignment does (ADR-views-v5 D3). Met while building the fix for #3427, which makes more such writes provable.
Part: #3427
Changelog: none
Reviewed: d7e4dca4ff6b628c1bcd10b269247ee6a6d46f873786ef1b8dc1824c4c03960f
Pushed: local 09a2681d1b9fb60be8a374616c012684c8b9699a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
