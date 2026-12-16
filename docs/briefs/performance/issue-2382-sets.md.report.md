Result: partial
Files: crates/nikaia-std/src/compiler/check_visit.nika crates/nikaia-std/src/compiler/prove_terms.nika crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_visit.rs crates/nikaia-std/src/compiler/lowered/prove_terms.rs crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: Compiler allocates less in the check walks and property names
Body: check_visit_preorder_into and check_visit_expr_blocks_into walk with one stack of borrows instead of two fresh lists per node (a leaf allocates nothing); property_base finds the literal ".prop@" instead of formatting f".{property_mark()}" on every call; ProverScope::rebind reuses the length name it already computed. Measured on `target/fast/nikaia check --bounds scripts/gate.nika` under callgrind (same output): calls to __rust_alloc 1,469,141 -> 1,390,224 (-78,917, -5.4 %), Ir 898,872,750 -> 884,421,589 (-1.6 %); by site: check_visit_expr_blocks 32,172 -> 0, check_visit_preorder 14,686 -> 0, property_base 15,252 -> 72, Text::write_str 99,610 -> 82,732.
Part: #2382
Tests: target/fast/nikaia test --std 155 passed; nikaia test --both-settings --project tests/compiler --filter property/rebind/visit/bounds_shadow 11 passed; --filter bound/field/closure 325 passed; lower-std fixpoint holds (second lower-std and rebuild change nothing); pre-push green; no new test (no behaviour change, output of check --bounds gate.nika identical)
Gate: green
Deviation: the 800,000 bound is not reached: 1,390,224 calls to __rust_alloc at HEAD+this commit (my measure counts every call to __rust_alloc; the issue's 1,073,539 at dac6404f used a narrower count, so the two figures are not comparable without its method)
Found: none
Needs: none
Changelog: Performance: the compiler's check walks and property-name lookups allocate less (about 79,000 fewer allocations on a bounds check of scripts/gate.nika, 1.6 % fewer instructions)
Issue: broke I5: "at most 800,000 direct allocator calls" names no counting method (direct calls to __rust_alloc give 1,469,141 at f0fc69db, the issue says 1,073,539 at dac6404f); the measure command and the awk counting it should be in the issue
Owner: none
Comment: #2382 Sites left after this commit (calls to __rust_alloc on check --bounds scripts/gate.nika, callgrind): BTreeSet<Text> clone_subtree 118,132+37,415 (ProverScope::clone 10.8k, prover_outside_block 11k, outside_fills_block 3k, ProverWhere::inside 2.2k clone whole sets; needs lazy or shared sets, a design change), list::grown<i64> 88,758, Text::write_str 82,732, Ty::clone 64,230+14,856, clone_subtree<Text,Text> 35,854, clone_subtree<Text,i64> 34,121, VacantEntry insert 33,757, visited_in_expr'2 32,522 (emit_walk: its _into form trips the lower-std keep-plan defect already filed); check_visit_expr_blocks and check_visit_preorder are cut to 0, property_base to 72.
Friction: `entry.clear()` on a String draws NK1171 "`String` has no method called `clear`" (bounds_rules.nika rules_capped_grown), so a reused text buffer could not be written; the edit was dropped (its saving was small since f"" allocates anyway)
Disk freed: none (target/nikaia-project-tests 1.4G, / 7.9G free of 252G, no new cache entry over 100 MB)
Reviewed: 38747f866804a3bd210d8198915cd17ad7dd8438f047e952350a9764a2c679e9
Pushed: local 0b10bb7b047f5899255123fd8529b859670d643c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
