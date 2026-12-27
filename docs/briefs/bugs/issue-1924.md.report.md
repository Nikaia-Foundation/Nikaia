Result: done
Files: crates/nikaia-std/src/compiler/bounds_frame.nika crates/nikaia-std/src/compiler/bounds_rules.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_frame.rs crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_found_rule_keeps_a_field_a_let_clone_of_a_type_declared_in_a_third_file_writes.nika tests/compiler/tests/a_found_rule_keeps_a_field_a_let_clone_of_a_type_declared_in_a_third_file_writes.stdout
Commit: Bounds: a field another file writes through a type a third file declares keeps the other types' found rules
Body: Cause traced: bounds_frame.nika fields_type_of / fields_items_of typed a base only through struct declarations of its own file (field_types), so `for v in h.others { let mut c = v.clone(); c.rows = [] }` with `Holder` declared in a third file recorded the bare `rows` and rules_candidates dropped every `rows` rule (`Kept.rows`). The scan now keeps the path (`Holder.others[].rows`, `T.m()`), BoundsBeside carries its file's field_types, and rules_changed_name (bounds_rules.nika) resolves the path against the whole package's declarations (as it already did `f().field` by returns, #1930); an unknown step falls back to the bare name (fail closed). Probe (3-file package, `nikaia check --bounds src/lib.nika`): before `14 self.rows[self.m - 1] checked: an index held in a field, which no rule ...`, after `proved`; ADR-369 D4: a write to another type's field does not take a type's rule away.
Fixes: #1924
Pushed: local 14c1e89ea9d6da8083162ca3b4f38a15aa1c2f83
Tests: new a_found_rule_keeps_a_field_a_let_clone_of_a_type_declared_in_a_third_file_writes (both settings) fails on $NIKAIA_OLD (rows checked) and passes now, with a `Spoiled` control that stays checked; a_found_rule_drops_a_field_written_beside, ..._a_list_item_or_a_clone..., ..._a_local_of_another_type..., ..._an_if_of_another_type..., a_found_rule_beside_a_mut_list_parameter green; lower-std fixpoint (no other lowered file moved), cargo check --features compiler, clippy, pre-push (expectations 800) green
Gate: green
Deviation: the supervisor's comment asked for the checker's expression types in BoundsBeside; the beside summary is built from the parse alone and cached per file (Parsed::bounds_beside, before the file is checked), so the fix resolves the scan's type paths against every file's struct declarations in Nikaia instead, no Rust touched. Done-when's "sv_walk.rs back to 22 proven reads" no longer applies: sv_walk.nika moved to packages/logic, out of the compiler package whose ledger_ops.nika wrote `changed.holds`; its lowered file has 33 proven reads at HEAD, unchanged by this fix
Found: none
Needs: none
Changelog: Bounds: a field another file of the package writes through a value whose type a third file declares (`let mut c = v.clone(); c.rows = []` over `h.others`) now takes away only that type's found rules (ADR-369 D4), so other types' reads of a field of the same name are proved again
Issue: wrong I5: the Done-when figure (sv_walk.rs 22 proven reads) went stale when sv_walk.nika moved to packages/logic, so the case had to be rebuilt as a 3-file probe
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.9G kept, / 8.1G free)
Reviewed: 879325750e7013925d3419620de3c01cdc0a8bfc069a6ac55b54deb01fb58e63
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
