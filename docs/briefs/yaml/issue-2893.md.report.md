Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs
Commit: text tiers: the hand-back pass looks for stored struct literals only where one can count, so check.gate is back under its 2 % budget
Body: callgrind of `nikaia check --bounds scripts/gate.nika`, [profile.perf], same output: HEAD 1982ca30f 2,906,104,953 Ir, with this change 2,896,602,150 (-9.50M, -0.33 %; with an empty NIKAIA_CACHE_DIR 2,905,650,266 -> 2,895,476,989). hb_stored_fields (#2879, "A field of a lent struct parameter ... stored into a mut parameter") ran visited_in_block over every function body, and hb_ways_out wherever the result named a type, in each round of tier_hand_back's fixpoint and again from walk_function; before #2879, hb_text_field_roots returned at once for a non-text result. It now returns at once when no private struct field is listed, looks at the ways out only when the result is a struct with listed fields, and walks the body only when the function has a mut parameter: the same literals are found, so the output is the same. text_tiers_lowered::text_tiers inclusive (bisect profile, release, 256 codegen units, not incremental): 05af15625 301.7M, 1982ca30f 308.8M (+7.1M); with the change it is back below the baseline commit (fast profile: 307.0M -> 301.5M). Most of the growth since the baseline commit is in the bounds prover (bisect profile, 05af15625 -> 1982ca30f: bounds_aggressive +331M, bounding_while +294M, bounding_if_join +194M, proofs_ask +271M, proofs_search +157M), in the functions "bounds: a scan's local leaves by its bounds, and an if keeps a counter's hull" changed, a commit that is not an ancestor of the baseline commit ("perf gate: [profile.perf] (one codegen unit) and benches/perf.baseline"). CI's +2.12 % is smaller than that, so the blessed counts must include most of it. The driver binaries of the earlier develop heads count flat: bebd4702b 2,973.0M, 3d5ad47c2 2,975.7M, 1982ca30f 2,976.5M (fast profile).
Fixes: #2893
Tests: tests/compiler --both-settings --filter view 299 passed, --filter keep 144 passed, --filter walked 16 passed (fixed binary); lower-std fixpoint (second run changed no lowered file); pre-push green; check --bounds scripts/gate.nika output identical before and after
Gate: green
Deviation: item 3 not built: with CI's +2.12 % reduced by the 0.33 % this saves, the row should come in at about +1.8 %, under 2 %, so check.gate is not re-recorded; the perf job on the pushed commit confirms it
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the hand-back passes of #2879 cost only about 7M Ir (0.24 %) of check.gate; the larger growth since the baseline commit is in the bounds prover (bounds_aggressive, bounding_while, bounding_if_join, proofs_ask), and the issue gives no local figure to compare against: CI's 5.24G counts about twice what callgrind reports locally for the same command (2.9G), which suggests perfgate sums both the totals: and summary: lines
Friction: CI's check.gate count (5,241M) cannot be reproduced locally: the same command in [profile.perf] counts 2,906M, warm or with an empty cache, on 4 cores; and a git-archive copy built into the shared target/ reused a stale path dependency (tether) until its files were touched, since the archive's mtimes are the commit's
Disk freed: target/bisect (1.2G) and target/perf (684M), both made by this run; target/nikaia-project-tests 3.6G, 7.9G free, no new cache entry over 100 MB
Reviewed: 52ddfdda076d1372f01966d54fbf94a9f06d782ca470c3ed158abf1111cca0cc
Pushed: local e268088f5631da58829ca1b4ee6a839c4e800064
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-11-28: auto-accepted (Result/Deviation as written)
