Result: done
Files: crates/nikaia-compiler/src/check_walked.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_walked.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/project_check.nika crates/nikaia/src/check/mod.rs crates/nikaia/src/project.rs crates/nikaia/src/testing.rs crates/nikaia/tests/it/reflection.rs tests/compiler/tests/a_btree_map_extended_by_the_maps_of_a_loop_keeps_the_later_value.nika tests/compiler/tests/a_btree_map_extended_by_the_maps_of_a_loop_keeps_the_later_value.stdout
Commit: The unrolling report is merged in Nikaia, and a test pins BTreeMap.extend's later value
Body: `BTreeMap.extend` was already in std (test a_map_extends_from_a_map_a_list_and_a_drain); this run adds the shape the move uses, map fields merged in a loop over an existing key. `check::unrolling_report` (Rust) is now `check_walked_unrolling_report` in check_walked.nika; `ProjectCheckExplainHost::unrolling_report` became `unrolling_facts(at)`, the walk's facts of one unit, so the host keeps its number of methods and only hands over the walk.
Fixes: #1172
Tests: nikaia test --filter a_btree_map_extended, a_map_extends_from: ok; it reflection:: 8 ok, project a_shape_walk_reaches_across_the_files_of_a_package (`build --comptime`) ok; clippy no errors; lower-std fixpoint reached. No fails-before run: `extend` already worked, the move changes no output.
Gate: green
Deviation: none
Found: a map filled only with text literals is refused as a struct field's value, where a `Vec[String]` and a `BTreeSet[String]` filled the same way run. Probe (whole file, `nikaia run b.nika`, built from HEAD 2026-12-23): `use std::collections` / `struct Found { pairs: collections::BTreeMap[String, i64], }` / `fn found() -> Found {` / `let mut pairs: collections::BTreeMap[String, i64] = collections::BTreeMap()` / `pairs.insert("a", 1)` / `return Found { pairs }` / `}` / `fn main() throws { println(f"{found().pairs.len()}") }`. Today: `error[NK1106]: Found.pairs holds a collections::BTreeMap[String, i64] whose keys are their own, but you're giving it a collections::BTreeMap[String, i64] whose keys are views.` Expected: prints `1` (ADR-text-representation-v2 D29: a field or a map's key or value only literals flow into holds a view of static text). Also fails with NK1106: `HashMap[String, i64]` with `insert("a", 1)`; `BTreeMap[(String, String), i64]` with `insert(("a", "b"), 1)`; `BTreeMap[i64, String]` with `insert(1, "a")` (values). Works: the `BTreeMap[(String, String), i64]` returned directly, and a key built with `f"a{1}"`. Cause suspected: `adopt` in crates/nikaia-compiler/src/text_tiers.nika returns early for a map or a `HashSet` (its comment: the hash seed, ADR-010 D9), so the `let` is not linked to the field it goes into; check: let that return pass for `BTreeMap` (it has no seed) and run the probe.
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: 5f28d2b1c9a43c83ffa7cdd99e96e548f2dda25ca7f0a73255c35f32305ca1a2
Pushed: local ebf2a4ccd4e5ecd79efc1c7182210a6c56eddf56
Disk freed: none (target/nikaia-project-tests 2.2G, 29G free on /; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
