Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/mixed_map_collect_lent_tuples.nika tests/compiler/tests/mixed_map_collect_lent_tuples.stdout
Commit: checker: a mixed map collected from a walk of lent tuples copies them out before either_pairs
Body: The tier pass puts `either_pairs()`/`either_keys()`/`either_values()`/`either_items()` between a walk and its `collect` (ADR-collections-v4 D36), so the #2601 tuple_collects check in check_core_method.nika saw that step, not the lent walk, as collect's receiver and never marked the walk: `ps.iter().either_pairs().collect()` over `Iter<(&str, &str)>` was rustc NK1343. The check now looks through such a step to the walk below it (traced, settled by the lowered text gaining `.cloned()` before `.either_pairs()`); the probe of #3271 prints 3, the either_keys shape prints `3 3`.
Fixes: #3271
Tests: new tests/compiler/tests/mixed_map_collect_lent_tuples (both settings) failed on $NIKAIA_OLD with NK1343 (either_pairs over Iter<(&str,&str)>, either_keys over Iter<(&str,i64)>), green now; collect_pairs_into_map, --filter tuple (90), --filter either (24) green; lower-std fixpoint stable; clippy, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a map of mixed text (literal and owned keys or values) collected straight from a walk of a list of tuples no longer fails in rustc (#3271).
Issue: complete
Friction: none
Disk freed: none (project-tests cache 2.0G, / 4.8G free, no new entry over 100 MB)
Reviewed: 0d7df7e5e7fd750fecbd1b091d5806d602d271f66a2ef9087e9593e21efee2a0
Pushed: local 5d1779276c2648a2a743ad301ad4f9e0c6ad8a36
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
