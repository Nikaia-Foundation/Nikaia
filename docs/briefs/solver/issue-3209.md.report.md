Result: done
Files: crates/nikaia-std/src/compiler/bounds_derived.nika benches/lowering/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_derived.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/dump.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_elim.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_sat.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_smt.rs crates/nikaia-std/src/compiler/lowered/migrate_views3.rs crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs examples/json/nikaia.proofs packages/logic/nikaia.proofs packages/yaml/nikaia.proofs tests/compiler/tests/a_cut_on_the_left_of_an_assignment_is_written_into.bounds tests/compiler/tests/a_parameter_below_a_multiple_of_a_length_is_derived.bounds tests/compiler/tests/a_range_end_reading_a_parameter_gets_a_derived_claim.bounds tests/compiler/tests/a_step_that_cannot_overflow_is_derived.bounds tests/compiler/tests/a_struct_results_field_carries_the_callees_found_facts.bounds tests/compiler/tests/prove_element_bound_end.bounds tests/compiler/tests/a_position_of_a_list_the_callee_never_sees_is_derived_below_the_most_length.bounds tests/compiler/tests/a_position_of_a_list_the_callee_never_sees_is_derived_below_the_most_length.nika tests/compiler/tests/a_position_of_a_list_the_callee_never_sees_is_derived_below_the_most_length.stdout 
Commit: A parameter a number is added to derives p < 2^60, the most a length is, from callers that hand it a position of a list it never sees
Body: ADR-prover-found-facts-v1 D11 asks of a parameter p in p + k only p < xs.len() - (k - 1) of the callee's own lists, so a position of a caller's list (view_changes' vc_method_keeps/lends index + 1) stayed checked; derived_widened now also asks p < 2^60 (length_below, ADR-prover-walk-v1 D13), after the length claims so it pushes none out. lower-std --bounds --asserts at HEAD before it: 1811/2761 operations (65.59 %, "The prover reads a tuple result's whole-number parts" had already won the figure back above 65.51 %); with this change 1825/2761 (66.10 %), indexes unchanged 3740/4728, D11 callers group 283 -> 269, no new reason group. Reflow of bounds_derived.nika committed alone first. The new derived claim adds entries to the committed nikaia.proofs (refreshed).
Fixes: #3209
Tests: new tests/compiler/tests/a_position_of_a_list_the_callee_never_sees_is_derived_below_the_most_length (both settings; on $NIKAIA_OLD its index + 1 stays checked, now proved); the 101 tests with derived claims in .bounds: 94 pass unchanged, 7 re-blessed (each gains the claim line, two gain a proved n + 1 / at + 1); ledgers.nika --check then --refresh; lower-std fixpoint; pre-push green
Gate: green
Deviation: To build 1 (a per-function diff of c6a664aa against d5d70d69) not run: no binaries of those commits are kept and HEAD already held 65.59 %, so I went straight to the largest group in the range's code (D11 callers, view_changes index + 1)
Found: none
Needs: none
Changelog: Derived preconditions: a parameter a number is added to is proved below 2^60 from callers that pass a position of their own list (14 more operations proved in the toolchain, 66.10 %)
Issue: broke I5: the target figure was measured on the driver's tree, and HEAD already held it again by the time the run started (65.59 %); the issue did not say to measure HEAD first
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, 9.4G free on /, no new cache entry over 100 MB)
Reviewed: 446596d2c3ccda84cafaa72d624d94dde0485c7c40db514147eac4dbb9260931
Pushed: local 066be25bb5519bf45ed603016ee849d7e24bae9d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
