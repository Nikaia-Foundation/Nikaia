Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/nikaia.proofs tests/compiler/tests/a_dependency_types_field_kept_by_a_let_mut_or_a_mut_parameter_is_a_prover_name.nika tests/compiler/tests/a_dependency_types_field_kept_by_a_let_mut_or_a_mut_parameter_is_a_prover_name.stdout
Commit: A dependency type's field is a prover name through a let mut literal and a mut parameter, so a write keeps its rule (ADR-prover-walk-v1 D3, ADR-369 D2)
Body: prover_walk.nika: new prover_mutable_literal names each field of a `let mut x = T { .. }` that no later statement changes (elements_change); new prover_dependency_fields reads a dependency type's fields from the ledger (own.types, library.types) for both non-mut and mut parameters (mut: only fields elements_stay keeps); prover_parameter_path split out of prover_parameter_fields, same logic. nikaia.proofs files are the ledgers lower-std and the test run rewrote.
Fixes: #3419
Pushed: local 272cd8698c2fe9734075687763277b2abc35f915
Tests: new test a_dependency_types_field_kept_by_a_let_mut_or_a_mut_parameter_is_a_prover_name passes --both-settings, failed on the unfixed binary 17a9f1677 (case 1: NK1300 at 6:9 and 14:5); --filter dependency_type 8, rule 66, mut_parameter 32, literal 113 passed; pre-push green incl. expectations (791 tests); lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A write to a dependency type's pub field through a `let mut` binding or a `mut` parameter now proves the type's rule from the other fields the walk knows, instead of NK1300 (#3419)
Issue: broke I5: the Found's probe named no library file, manifest or command, so the shape was rebuilt by hand
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.9G, disk 5.2G free, no new entry over 100 MB)
Reviewed: d88134631c0f7e2ea7793e91c68d2d1a30f431a7cebdc24cefad45c3618a8d4d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
