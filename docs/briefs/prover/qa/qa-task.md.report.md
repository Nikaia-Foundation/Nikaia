Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/package_graph.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/package_graph.rs crates/nikaia-compiler/src/nikaia.proofs docs/warnings.baseline tests/compiler/tests/a_walk_kept_by_another_walker_leaves_the_book_whole.nika
Commit: Fix the new Nikaia warnings the batch added (NK1261, NK1350, NK1394, NK1111) and lower the census
Body: short-checks was red only on scripts/warnings.nika. Dropped redundant `ref` on String params, dropped last-use `.clone()`s, bound graph_place's fixed text in a let (NK1394), wrote awk `{ print $0 }` in the test (NK1111); census lowered; WALK_VERSION 10.3 to 10.4 (walk-version check, no behaviour change); lowered/ and nikaia.proofs regenerated.
Pushed: local b39643ba76206926ae2991c18b4cbb99a946e4c4
Tests: warnings green; a_walk_kept_by_another_walker_leaves_the_book_whole ok; lower-std fixpoint
Gate: green
Deviation: none
Found: package_graph.nika: `fn graph_place(mut scan: GraphScan, name: ref String, keep fixed: ref String)` pushing `fixed` unclone'd makes `nikaia check` refuse the unrelated `graph_last(name: ref String)` with NK2302 (`("", name)` at line 145); HEAD without `keep` is fine. Suspected false keep inference (keeps.nika); no decision yet, not isolated to a small probe.
Needs: none
Changelog: none
Issue: complete
Friction: warnings.nika run with no paths counts 0 files and says green; it needs the PATHs.
Disk freed: none
Reviewed: d028dff4d3a0bf6b5c4f8c7672e473fe7bb736f96160e7694b86ed59a7d0bf6c
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
