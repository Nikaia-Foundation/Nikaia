Result: done
Files: crates/nikaia-compiler/src/emit_host.nika tests/compiler/tests/an_index_read_inside_a_place_index_is_a_value.nika tests/compiler/tests/an_index_read_inside_a_place_index_is_a_value.stdout crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/emit_host.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_lia.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_check.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_elim.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_pb.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_pre.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_proof.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_row.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_sat.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smt.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_strategy.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_theory.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_xor.rs 
Commit: emit: an index read inside a place's index is a value, not a mut slot
Body: `t.occ[form[at]].push(p)` with `form[at]` proved in range lowered the inner index as `proven::slot(&mut form, ..)` (rustc NK1343): the place path passed its flow with `in_a_place` into `emit_core_index_expr`; that now emits the position with `in_a_place: false`. Met while building the solver fix for #4356. The lowered set also brings lowered/logic up to the committed packages/logic (lower-std output).
Changelog: none
Tests: the new test prints "1 1 1"; before the fix it gave NK1343 (pin 011d800b and target/fast before the change)
Gate: green
Reviewed: 1be37cc70660f7f1e77fe88b8c3c280085ca18a33b0cb6eba61d7243d3198a76
Pushed: local ba95fdba15acf31c11cea1d5282a456c6aa677db
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
