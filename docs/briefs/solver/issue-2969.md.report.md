Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/render.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_tuple_results_part_carries_the_callees_found_facts.bounds tests/compiler/tests/a_tuple_results_part_carries_the_callees_found_facts.nika tests/compiler/tests/a_tuple_results_part_carries_the_callees_found_facts.stdout
Commit: The prover reads a tuple result's whole-number parts as D10 reads a struct's fields, and a field read off a call
Body: The chain loop's `steps[at - 1]` under `while at > first` (emit_list_chain) stayed checked because `first = emit_list_cursor_steps(..).2` had no fact: D10 (ADR-prover-found-facts-v1) found facts only for the fields of a struct result bound to a name. Now bounding_struct_wholes gives a tuple's whole-number parts by position, bounding_field_built reads them out of a tuple literal at a return, and bounding_let takes `let x = call().f` (struct or tuple) as `let c = call()` would take `c.f` (new bounding_field_read_found / bounding_part_found; the per-field body of bounding_fields_found split into bounding_field_found). A tuple taken apart (`let (a, b) = call()`) is left out: its reason cites #3284, no decision yet. lower-std --bounds --asserts at c974f3597 against the change: indexes 3737/4728 -> 3740/4728 (79.04 -> 79.10 %), operations 1805 -> 1811/2761, left at run time 2275 -> 2266; site diff without line numbers shows only gains (8 sites in emit_list_chain lines 4372-4377, render.nika `at.0 + 1`), no new reason group.
Fixes: #2969
Pushed: local 0191b6a111a6d7d26cf25931036f580c21f10ba4
Tests: new a_tuple_results_part_carries_the_callees_found_facts (--both-settings, ok); on the old binary ($NIKAIA_OLD c974f3597) its sites at lines 25-29 and 36 were checked (D13 counter, ADR-369 D4 field reasons), so the .bounds fails there; a_struct_result* (4, ok); ledgers.nika --check current; clippy, cargo fmt, pre-push green
Gate: green
Deviation: To build 1 (a diff between a06ba5e1 and 3c613a3b) was not run: no binaries of those commits exist in target/bins and a cold build of each is not allowed; the sorting was done on HEAD c974f3597 instead, where the chain-loop code's unproved sites are its `steps[at - 1]` reads (built here) and `args[0]`/`given[0]` of method arguments, which no length fact bounds (the existing "fixed index into a list no fact gives a length" group, a reading with no bound)
Found: none
Needs: none
Changelog: The prover proves what a call's tuple result holds in a whole-number part (`cursor(steps).2`, `c.2`), as it did for a struct's fields (ADR-prover-found-facts-v1 D10); the chain loops the compiler writes drop their index checks (#2969)
Issue: broke I5: the Done-when figure (78.80 %) was already met at HEAD (79.04 %) by later work before this run, so it no longer measured this issue's sites; To build 1 named commits whose binaries no run keeps
Owner: none
Comment: none
Friction: none
Disk freed: target/i2969 (two bounds reports); cache target/nikaia-project-tests 1.6G, disk 12G free of 252G, no new cache entry over 100 MB
Reviewed: 76e306bee98f8f30eb9059f46693553535d51908363011ae8355fe937a0e3c16
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
