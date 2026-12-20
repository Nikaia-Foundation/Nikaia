Result: partial
Files: packages/logic/src/sv_pb.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/tests/pseudo_boolean_cuts_are_deleted.nika packages/logic/tests/pseudo_boolean_cuts_are_deleted.stdout packages/logic/tests/pseudo_boolean_cuts_through_clauses.stdout crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_pb.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smt.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_strategy.rs packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: pseudo-Boolean constraints propagate through RoundingSat's watches
Body: A constraint of more than `pb_watch` literals (default 0, every one, sv-params-8) counts only the literals it watches, kept at its largest coefficient where it can; a falsified literal visits only the constraints watching it, a search goes round from a cursor and is skipped until a backjump once it found every open literal watched. On almost3reg-l030 at 40 cases: visits 4.91M -> 2.72M, 5.22 G -> 5.04 G Ir. The stats line counts visits. pseudo_boolean_cuts_through_clauses: `through` proves at 9 cases instead of 32 (search order).
Part: #4155
Changelog: none
Reviewed: 08e7f21500250e4375e300fe0cac4ddabfa372364f1f0eaeb3ec114e87f77edc
Pushed: local 5aaaade3bd7a735161c1316dea120dd194cd68ca
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
