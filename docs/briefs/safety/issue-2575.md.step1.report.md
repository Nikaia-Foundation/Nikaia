Result: partial
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/raw.rs
Commit: Raw pointers: raw::address of a list element carries the whole run's provenance, so offset reaches the other elements (ADR-pointers-v1 D2, D11)
Body: raw::address_mut(buf[0]) was lowered as a &mut of the one element, so the pointer's provenance ended at it and Part III 15.1's own example (p.offset(1).write(7)) is Undefined Behaviour under Miri's Stacked Borrows. The checker now notes every index into a Vec or an Array (CheckFacts.sequence_indices, not a Bytes) and marks raw::address / raw::address_mut calls in raw_calls; the emitter writes an element of a sequence as std's raw::element_address(&xs, i) / element_address_mut(&mut xs, i), the run's address moved to the element (bounds-checked as xs[i] is, safe Rust: NonNull::from(run).cast() and wrapping_add). Found by the Miri run of item 11 (next commit): a_raw_pointer_writes_into_a_list_element, a_raw_pointer_taken_again_after_its_list_changed_runs and a_raw_pointer_that_stays_in_its_scope_builds failed under Stacked Borrows before and pass after.
Part: #2575
Changelog: Raw pointers: `raw::address(xs[i])` and `raw::address_mut(xs[i])` of a list or array element give a pointer that `offset` may move to the other elements of the run, as Part III 15.1's example does (ADR-pointers-v1 D2)
Reviewed: 4400671cd54e9e8997b0059b416d389dd4264e1a5a0da9510ec525fa0ce29ec5
Pushed: local c58ac28f253d5583079cb4bd7d5f75b954e68477
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
