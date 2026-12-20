Result: done
Files: crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs tests/compiler/tests/a_literal_in_a_test_block_is_read_as_a_literal_not_a_write.bounds tests/compiler/tests/a_literal_in_a_test_block_is_read_as_a_literal_not_a_write.nika tests/compiler/tests/a_literal_in_a_test_block_is_read_as_a_literal_not_a_write.stdout crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs packages/logic/nikaia.contracts packages/logic/nikaia.proofs
Commit: bounds: a struct literal in a file's own test block is read as a literal, not as a write that drops every found rule over its fields
Body: Cause traced (env-gated eprintln in lowered rules_candidates): sv_simplex.nika's test "past i64 the entering variable is scored..." builds `SvBigRow { cols: [..], ks: [..] }`; `bounds_tests_changed` (ADR-prover-loops-v1 D18) recorded each literal field as changed (`fields_inits`), so `SvBigRow.cols`/`.ks` went into `lost` and no rule of SvBigRow was a candidate (`rules: none` at line 564). Now a scan of the file's tests (`FieldsScan.tests`) records no change for a literal of a named type, and `rules_candidates` reads each test literal into `built` through `rules_literal` with `named` false (`rules_test_built`), so a rule holds only where every test literal builds the fields as the rule says; a list given by a name in a test is `other` and loses the rule (no walk asks it). `with` and assignments in tests still drop as before. WALK_VERSION 1.2 -> 1.3 (proves more). With it a fresh walk of packages/logic proves sv_simplex.nika:564 `x.ks[at]` (rules: SvBigRow: length cols ks; 211 of 448 indexes proved, was 208); packages/logic/nikaia.proofs rebuilt from scratch (a plain build kept the old walks, D19) and nikaia.contracts: sv_big_coef no longer panics; lowered/logic sv_simplex.rs reads x.ks unchecked there and in sv_big_combine.
Fixes: #3262
Tests: new a_literal_in_a_test_block_is_read_as_a_literal_not_a_write (fails on $NIKAIA_OLD: line 34 `x.ks[at]` checked, expected proved; green on the new binary, both settings); green: a_function_a_test_calls_derives_no_precondition, a_test_that_breaks_a_found_rule_keeps_its_check, a_test_that_writes_a_list_field_keeps_its_bound, a_row_built_by_a_helper_..., a_search_over_a_struct_..., a_value_handed_on_in_a_format_hole_...; lower-std fixpoint stable; pre-push green (expectations 900, walk-version)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds walk: a struct literal in a file's own `test` block no longer drops the found rules over its fields; it is checked by what it builds each field as
Issue: wrong I7: the Found said the cause of the missing fact was unknown and the last run suspected the rule round of sv_big_reduced; the check showed the rule was no candidate at all, dropped by a test block's literal under D18 (bounds_tests_changed)
Owner: none
Comment: none
Friction: `check --bounds` on packages/logic reuses kept walks across a `y` walk-version raise and the committed nikaia.proofs, so a proof the new walk adds shows only on a copy without target/ and nikaia.proofs (3 min); a plain `nikaia build` of the copy rewrote no ledger
Disk freed: scratch logic copy removed; target/nikaia-project-tests 486M, / 36G free of 252G
Reviewed: c7bce1c16e23b4524a7a5b4215b9bbbf897ac261917a1919c8ce8cfb669b67ce
Pushed: local 8f75065ad516933a85f5359f5ed6beab9c5bd7bb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
