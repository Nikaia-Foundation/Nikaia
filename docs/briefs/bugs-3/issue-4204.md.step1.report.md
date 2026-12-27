Result: partial
Files: crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_reasons.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/build_eval.rs crates/nikaia-compiler/src/lowered/check_calls.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/describe.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/prover_state.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/text_tiers_write.rs  tests/compiler/tests/a_get_by_a_loop_counter_with_a_jumping_fallback_binds_the_element.nika tests/compiler/tests/a_get_by_a_loop_counter_with_a_jumping_fallback_binds_the_element.stdout
Commit: emit: a list's `get` by a count names its index type, so `v.get(i) ?? continue` in a `for` over a literal range builds
Body: `for i in 0..<3` leaves `i` an integer rustc has not settled, so `count::of(i)`'s associated type, and with it what `get` hands back, was unknown on the next line; every list failed, not only one of optionals. The emitter writes `get::<usize>(count::of(i))`.
Part: #4204
Changelog: `v.get(i) ?? continue` inside `for i in 0..<N` builds where it failed with NK1343, over a list of optionals and over any other list.
Gate: green
Reviewed: 01adda07c705b71a9493fb34ff82a3256786eefb89385edb8824250eea18213d
Pushed: local 9bb4cc5a15c361604ea1e576033943c32106486f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
