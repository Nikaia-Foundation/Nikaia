Result: partial
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/check_visit.nika crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/check_visit.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/ty.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_coalesce_with_a_jump_is_no_argument_made_in_the_call.nika tests/compiler/tests/a_coalesce_with_a_jump_is_no_argument_made_in_the_call.stdout
Commit: The compiler allocates less: check walk, outside scopes, method index (1,390,227 to 1,318,420 allocations)
Body: check_visit_preorder_into walks into its one list (no waiting list); prover_outside_block saves the operands only for a guarded then block, and saves the rest without leaving (OutsideSaved); prover_join moves the arm scopes in instead of cloning them; method_index grows a bucket in place. Plus a lowering defect fix in buffers.nika (makes_a_source): an argument written as x ?? return out no longer counts as a source the call makes, so the function no longer gets a false __keep. Before the fix this drew rustc lifetime errors (NK1343). Test added: a_coalesce_with_a_jump_is_no_argument_made_in_the_call.
Part: #2382
Tests: these filters pass with nikaia test --both-settings --project tests/compiler: keep (192), coalesce (37), outside (53), sink (18), tether (7), bound (110), prove (179), method (92). The new test failed on the unfixed compiler (NK1343, rustc lifetime). check --bounds scripts/gate.nika prints the same output as the base binary. pre-push: adr-refs red on two files that are not mine (view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika cite ADR-views-v4 D37). Everything else green.
Gate: green
Deviation: the 1,100,000 target is not reached: 1,318,420 calls to __rust_alloc (callgrind, target/fast/nikaia check --bounds scripts/gate.nika, 2026-12-06, on HEAD plus this commit), down from 1,390,227.
Found: The ProverScope sets are cloned at each if and arm: about 126k calls from BTreeSet<Text> clone_subtree (94k + 31.8k), of which ProverScope::clone 8,646, prover_outside_block 4,088 and ProverWhere::inside 2,220 (callgrind, 2026-12-06). Cutting them needs sets that are shared or persistent. No decision yet.
Found: Place::allocate through grown<i64> makes 79k calls: check_visit_children_into 36k, check_visit_preorder_into 13.7k, merged_ids 9k, check_visit_expr_blocks_into 8.5k. Suspected cause: each child list of the check walk is a fresh List<i64>. Settling check: callers.sh on grown<i64> after a closure-based child visit.
Needs: #3307
Changelog: The compiler makes about 5 % fewer allocations when it checks a program with bounds (1.39 M to 1.32 M on scripts/gate.nika).
Issue: ok
Friction: lower-std kept an unchanged cache entry across a lowering fix; NIKAIA_LOWER_CACHE_SALT=r2382a bypassed it. A lowering fix had to be built before the change that needed it (bootstrap), which cost two cycles.
Disk freed: none (cache 1.4G, disk 8.7G free of 252G, no new entry over 100 MB)
Reviewed: 2377daaf26018da9fb284729803f47cb33d9729802e8561e9ef071e7af75385d
Pushed: local 6a39ab5eaa3ac64a37021cecf3f4c7f7f754b659
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #3307
Pushed: 6a39ab5e (pushed by drive.nika in dc372dea)
Supervisor: 2026-12-06: accepted (Result/Deviation as written; the rest is #3323, #3324 and #3307)
