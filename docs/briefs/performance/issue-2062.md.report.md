Result: done
Files: packages/logic/src/prover_arena.nika packages/logic/src/logic_alethe.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/bounds_rules.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_alethe.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/prover_arena.rs
Commit: bounds walk: the arena numbers its variables, nearest facts by number
Body: TermArena interns variable names (var_ids, var_nodes, var_names) and keeps per node the sorted variable numbers it reads (reads, variable_ids; nodes a builder appends to nodes itself are counted at the next arena call, read_all); var() returns the existing node. bounding_nearest works on the numbers with a heap of open ways instead of a scan per turn (same order: nearest, of one distance the newest); bounding_known, bounding_forget_parts, rules_marker_stands and rules_capped_grown ask by number (mentions_numbered, variable_name). logic_alethe.nika:609 clones the source arena; prover_loops.nika:331 still gets a fresh name. Callgrind: check --bounds bounds_capped_rules_probe 21,288,242,684 -> 13,854,592,526 Ir (-34.9 %); check prove_struct_rule_candidates 1,979,196,854 -> 2,005,414,601 (+1.32 %); check --bounds of it 5,013,811,064 -> 5,058,870,572 (+0.90 %); all three outputs byte-identical. The first commit 95103cfb fixed the checker defect this hit (a for over a call handing back ref Vec[i64] bound &i64, rustc E0308).
Fixes: #2062
Tests: tests/compiler --both-settings filters bounds, prove_, solver_, logic, capped, a_for_over: 110 passed; nearest order pinned by the existing prove_a_read_after_many_lists (.bounds) and bounds_capped_rules_probe (.bounds); new test a_for_over_a_call_handing_back_a_view_reads_numbers failed on the unfixed compiler (NK1343) and passes; lower-std fixpoint clean
Gate: green
Deviation: reads hold dense variable numbers mapped to Var nodes (var_nodes), not Var node ids, so the per-ask tables are sized by variables, not nodes; mentions_numbered and the heap in bounding_nearest go beyond the issue's list, needed to reach the one-third figure
Found: none
Needs: none
Changelog: check --bounds about a third cheaper: the prover arena numbers its variables and keeps each term's sorted variable numbers, and the nearest-facts choice works on them.
Issue: complete
Owner: none
Comment: none
Friction: each bounds_*.nika cycle re-proves std, about 10-12 minutes, five cycles to reach the figure
Disk freed: scratch binaries and callgrind files removed; target/nikaia-project-tests 1.5G, / 12G free; no new cache entry over 100 MB
Reviewed: 34bf51245ba31f2e739f2cd48d595ddcf1a796aebcfd0ce3d384b2d391fb59e2
Pushed: local 415af215026d65681aaff806e6754eb4cdb68c55
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
