Result: done
Files: benches/map/README.md crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/table.nika
Commit: std's map table: hashbrown's @likely on insert_index's free-bucket test, the only weight of seven that lowers every count (#3920)
Fixes: #3920
Body: Each of hashbrown's seven probe weights written alone in table.nika and counted with benches/map/measure.nika: insert_index's @likely(bit != null) lowers knuc -300k, churn -47k, brc -39k, k-nucleotide -282k and holds the rest; find's @likely(eq) brings naive under hashbrown (-8.2M) but raises std_map brc +2.87M and 1brc +1.28M, so it is not kept; the empty-test and fixed weights raise nearly all; find_or_insert's three change nothing. Figures in benches/map/README.md.
Pushed: local ac7e69370634b7ce51d1c5a69d2c88a054cfc1ee
Tests: nikaia test --project tests/compiler --filter a_map_ --filter table --filter a_branch_weight: 97 passed; measure.nika outputs equal to hashbrown's on all seven workloads for each of 10 variants; lower-std fixpoint clean; pre-push green (expectations 896)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: std's map table - `insert_index` writes `@likely` on its free-bucket test as hashbrown does; of hashbrown's seven weights in the probe the only one that lowers every bench/map count (knuc -0.2 %, k-nucleotide -0.07 %) (#3920)
Issue: complete
Comment: #3912 find's key compare as @likely(eq(bucket[0])) (#3920, the weight #3912 asks for) makes naive's match the fall-through and counts 368,972,596 against hashbrown's 370,131,240 (-8.2M on the table), but raises std_map.nika brc 298,973,948 -> 301,841,823 and examples/1brc.nika 153,672,239 -> 154,950,999; the table does not keep it (benches/map/README.md, 2026-12-16): whether a weight that lowers the sum but not each count should stay is open
Friction: none
Disk freed: none; target/nikaia-project-tests 16G, / 17G free of 252G; new entries over 100 MB: rlib/df8bcfe6 11646 MB, rlib/e28fde87 439 MB, test-places/7dc92ecb 1145 MB, rust-library-splice/e0cab3f6 251 MB
Reviewed: 164659a4a44a80b094f62bd97a2e17b3d66e87fdb37afb36aa8d1661d5ee9a72
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
