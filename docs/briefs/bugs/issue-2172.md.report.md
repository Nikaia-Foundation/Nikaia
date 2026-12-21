Result: done
Files: crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_kept_list_map_of_a_map_runs_element_by_element.nika tests/compiler/tests/a_kept_list_map_of_a_map_runs_element_by_element.stdout tests/compiler/tests/a_kept_list_map_of_a_map_runs_element_by_element.stderr
Commit: A kept list map of a map runs element by element, into the list's own kind
Body: emit_kept_maps (emit_core_calls.nika) writes a chain of maps whose inner maps the checker fused (fused_maps) as one pass of the root list's own map (ListExt::map keeps Vec or block::List), the steps inside through the generic __nikaia_apply (no E0282); nikaia.proofs holds the new code's proofs.
Fixes: #2172
Tests: new a_kept_list_map_of_a_map_runs_element_by_element both settings ok, fails on the unfixed compiler (stderr says multiply, the first step, not add); filters element_by_element 3 ok, an_overflow_in_a_chain 1 ok, map_ 114 ok, chain 30 ok + 2 failing only in parallel (an_overflow_in_a_chain_names_the_line_of_its_operation, a_cached_comptime_asks_no_toolchain), both ok alone; lower-std fixpoint clean; cargo fmt, nikaia fmt, clippy nikaia-std clean
Gate: green
Deviation: the outer pass is the list's own map (ListExt::map, which keeps the kind exactly) with the chain's steps in its one closure, not a hand-written for loop with push; the overflow names the line of the chain's first lambda (30), not the `+` of the second (32), as the #595 iter fusion already does (line 27)
Changelog: A list map of a map kept as a list builds no list between them: `xs.map(f).map(g)` runs f and g element by element into one list of xs's own kind (ADR-chain-loop-v2 D1, D6).
Issue: met I1-I13
Friction: tests/compiler `--filter chain` failed two unrelated programs under parallel load that pass alone
Disk freed: 0 (cache 1.9G, disk 8.6G free, no new entry over 100 MB)
Reviewed: d7cfbeb7e2cf726f48191f67984fded01b7c045ad3f00f427f9c58acbc5adb4a
Pushed: local 1b3a0d4d90dae6c0eb8a55305d5876027ae90214
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-12: accepted (ListExt::map keeps the kind, as meant; the overflow line in fused chains is filed as #3649 (ready))
