Result: partial
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_walks.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_state.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_walks.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_state.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/std.contracts tests/compiler/tests/a_list_map_runs_element_by_element_with_its_consumer.nika tests/compiler/tests/a_list_map_runs_element_by_element_with_its_consumer.stdout
Commit: A list map whose result goes into a for, a map or len runs element by element (ADR-342 D1)
Body: The checker records a list map whose lambda calls only pure methods, changes no outside name and touches nothing (check_walks a_lambda_touching_nothing, CheckFacts.fused_maps). The emitter writes it as into_iter().map(f), chained into the next map, a for, or count() for len, with no list built between. std.contracts: list::ListExt::map gains touches = [], as Seq::map has.
Part: #595
Tests: new a_list_map_runs_element_by_element_with_its_consumer --both-settings ok; failed on the unfixed binary (no "walked" line before the crash); tests/compiler filters map/list/for_/len 76+173+50+173 ok; nikaia-std --lib 137 ok; clippy, fmt clean; lower-std fixpoint clean; sysroot not run (only the std.contracts ledger line changed)
Gate: green
Deviation: D1 is built only where the map feeds a for, a map or len; a map.map whose result is kept as a list (let ys = xs.map(f).map(g)) and a map feeding .iter() are still eager
Found:
Needs: supervisor decision: map.map into a kept list needs a collect that keeps the list's kind (nikaia_std::list vs block::List): either a std helper (new Rust in std) or a generic helper emitted at each call site. Inlining R.map(|v| g(f(v))) fails in rustc with E0282 (an immediately called closure whose body calls a method)
Changelog: Faster list chains: a list map whose result goes into a for, another map or len runs element by element and builds no list in between, when its lambda touches nothing (ADR-342 D1)
Supervisor: 2026-11-19: accepted; D1 for a map feeding a for, a map or len is pushed (e79391f9, e6d25eb1); map.map into a kept list waits on the decision "map.map into a kept list needs a collect that keeps the list's kind" (#2172); the .iter() consumer and D3-D5 stay open on #595 (commented)
Issue: broke I8: no Done when; items 2-4 (measure D5, overflow at the end D3, filter without a branch D4) have no observable check written down
Owner:
Comment: #595 D1 is built for a map that feeds a for, a map or len. Still open: map.map into a kept list (needs a decision on the kind-preserving collect), the .iter() consumer, and D3, D4 and D5
Friction: commit.nika --dry-run appends Reviewed: after the Attribution: lines, so the Reviewed hash went into the commit message as a trailer
Disk freed: none; target/nikaia-project-tests 1.8G, / 7.8G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: c705e4bb8173a5b35b3eae4c86f112b7842caba694c5d08c39e9e3571683ad47
Pushed: local e79391f98ab5ac4803fdabae4cc96fc89c13f5ad
