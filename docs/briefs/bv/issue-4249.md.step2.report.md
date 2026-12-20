Result: partial
Files: packages/logic/src/sv_bv.nika packages/logic/src/sv_smtlib.nika packages/logic/tests/a_bv_bit_atom_is_decided_by_the_sat_core.nika packages/logic/tests/a_bv_bit_atom_is_decided_by_the_sat_core.stdout packages/logic/tests/a_bv_equality_of_constants_is_answered.nika packages/logic/tests/a_bv_equality_of_constants_is_answered.stdout crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smtlib.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_bv.rs packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: sv_bv: the reader blasts (_ BitVec w), its literals, =, distinct and ite into one formula per bit, constants folded (ADR-solver-bv-v1 D1, D3, D7)
Part: #4249
Reviewed: 880a21fe66d1eba036ed66f6d501fd1ffdeeaa7ef3048483bc691161de5690b1
Pushed: local cc7a1924e9955ad36e1b50b72ad05c204ee9f3fe
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhegiAdeTrG2dL94YxY
