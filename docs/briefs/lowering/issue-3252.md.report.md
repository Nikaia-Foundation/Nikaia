Result: done
Files: crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/boxed_part_looked_into_taken_from_a_mut_parameter.nika tests/compiler/tests/boxed_part_looked_into_taken_from_a_mut_parameter.stdout tests/compiler/tests/known/a_boxed_part_looked_into_is_taken_from_a_mut_parameter.nika tests/compiler/tests/known/a_boxed_part_looked_into_is_taken_from_a_mut_parameter.stdout
Commit: A match arm that looks into a boxed part takes it out of a mut place it assigns whole
Body: emit_core_match's taking arm (ADR-views-v5 D33) was skipped when the pattern looked into a boxed part (ADR-246 D5), so the part stayed a view into the box and `*e = x` drew rustc's mismatched types (NK1343). The taking arm now also covers D5: the choosing `match` names each boxed part `__nikaia_box{n}` with the `matches!(boxed::peek(..))` guard, the value taken out with `mem::replace` binds them by value, and the body opens and takes them apart as any D5 arm. The `|` form works through #3247's split. The known test of the issue is removed, its case lives in the new test.
Fixes: #3252
Tests: new boxed_part_looked_into_taken_from_a_mut_parameter (probe, `|` form both alternatives, else arms) passes both settings and failed on $NIKAIA_OLD (NK1343); filters boxed_part/taken/taking/mut_param 82 passed both settings; match/arm/boxed 194 passed; pre-push green (expectations 947 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `match` arm that looks into a boxed part and assigns its `mut` subject whole now takes the part out of the place, instead of ending in an internal compiler error.
Issue: wrong I3: the issue cites ADR-094 D7, archived; the live record is ADR-views-v5 D33 (pre-push adr-refs refuses the old number)
Friction: none
Disk freed: none (project-tests cache 447M, disk 52G free, no new entry over 100 MB)
Reviewed: 27eda62b3e2bda9232e712288b0f0f99499a2538351f40801c99e7b8510af2c9
Pushed: local 46d4d5fdc63a0a6f95aa7e5722184683183af1af
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
