Result: partial
Files: packages/logic/src/sv_pb.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/tests/pseudo_boolean_cuts_are_deleted.nika packages/logic/tests/pseudo_boolean_cuts_are_deleted.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_pb.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_sat.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smt.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_strategy.rs
Commit: logic: learned pseudo-Boolean cuts are deleted like learned clauses, their steps' bound entries at once
Body: reduce calls pb_reduce, which halves the learned cuts of glue above two that no analysis read since, writes Delete for each one's bound entry and numbers the constraints again; pb_learn deletes the intermediate bound entries of its steps. New parameter reduce_first; --stats prints the deleted cuts. sv_simplex.rs is the lowering of HEAD's sv_simplex.nika, missing from 4c970dbb9.
Part: #4155
Changelog: none
Reviewed: 3aebff6a1984dcbed5d81ee663c213e5d71b1bb6ccd98665263a5d876df61697
Pushed: local 046cf8422be2f1b63ebbb8d1144d2f1bb5b04c71
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
