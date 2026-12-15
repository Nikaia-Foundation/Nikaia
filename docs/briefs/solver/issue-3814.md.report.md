Result: done
Files: crates/nikaia-compiler/src/maps.nika crates/nikaia-compiler/src/emit_seeds.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: maps: a callee shape's counts are guarded where they are read, so the prover proves the map-seed walk
Fixes: #3814
Changelog: none
Reviewed: 52b5439d2fa247bd22caa911807ff0b877b924a199751e6b2c8ab4f850f458ee
Pushed: local 227568cb5b5c0f8cfe9f424905e717ae5b2a4fd3
Body: Commits 227568cb5 and 5cf45dbd5 (format only). Measured with HEAD's binary (lower-std --bounds --asserts + proved.nika, 2026-12-15): at e170a33af the figure was already 2035/3004 operations (67.7 %), above the 67.19 % of 45c9fb6a; then each unproved site at HEAD was git-blamed: 30 sites blame into 45c9fb6a..b74bb3ff, 17 to 23c70b8d4 (map seeds follow calls: shape_follows, result_paths, the into_result loop of the shape builder, emit_seeds_handed), 3 to cc4c47f20 (callee_adds, the at+j), 5 to 0b5feddc2 (emit_out.nika), 4 to 074fd9010 (fmt.nika), 1 to 24fe0fee0. The new code read a callee shape's counts (start, of_params, counts[i]) into indexes and sums the prover cannot bound; guards (ADR-269 D5) now check each count against the groups left before it is used (a broken shape doubts, or joins the result in the builder), `params_end = positions.len()` replaces `start + of_params`, and callee_adds and emit_seeds_handed check `>= 0`. Result: 2049/3007 operations (68.1 %), 4395/5354 indexes (82.1 %), left 2286 -> 2269; maps.nika 33 -> 17 unproved (operations 14 -> 3), emit_seeds.nika 34 -> 33. A separate first commit is the nikaia fmt both files lacked since 074fd9010 (lowered unchanged). Whether a proof was lost in the range is not settled: blame sees only the lines added there.
Tests: nikaia test --both-settings --project tests/compiler --filter map: 153 passed (also seed, map_holder, held_in_a_map, private_callee, map_handed: 17 passed); lower-std fixpoint (second run left lowered unchanged); cargo clippy -p nikaia-compiler --all-targets -D warnings clean; pre-push green incl. expectations (891); no new test: the change is proof guards on impossible shapes, no output changes
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Owner: none
Comment: none
Friction: `nikaia check --bounds crates/nikaia-compiler/src/maps.nika` ran over 10 minutes without output (killed), while the whole `lower-std --bounds --asserts` takes 5.5 minutes; proved.nika refuses an absolute report path, so the report had to be copied into the checkout root
Disk freed: none (target/nikaia-project-tests 2.1G, / 31G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
