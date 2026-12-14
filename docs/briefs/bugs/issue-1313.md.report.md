Result: done
Files: crates/nikaia-std/src/compiler/check_core_flow.nika crates/nikaia-std/src/compiler/lowered/check_core_flow.rs crates/nikaia-std/src/compiler/lowered.rs packages/logic/src/sv_smtlib.nika crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_smtlib.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs tests/compiler/tests/a_match_over_a_map_read_of_a_number_binds_a_copy.nika tests/compiler/tests/a_match_over_a_map_read_of_a_number_binds_a_copy.stdout tests/compiler/tests/a_match_over_a_map_read_of_a_number_binds_a_copy.stderr packages/logic/nikaia.derived packages/logic/nikaia.proofs
Commit: A match over a map's read of a number binds a copy, not the map's &T
Body: check_core_flow marked a match subject copied_walks only when its T? held a view of a copy type; a map read is typed the plain T? while Rust lends Option<&T>, so an arm binding the value got &i64 (return id, let y: i64 = id, a T? kept from the match; m.get(k) and m[k] alike). A map read site of a copy-by-value T now joins copied_walks, so the emitter writes .copied() on the subject. The logic package's fold drops its -1 sentinel for the match (bootstrap: lowered with the new compiler first, then fold).
Fixes: #1313
Tests: new test a_match_over_a_map_read_of_a_number_binds_a_copy fails on $NIKAIA_OLD (4x NK1343 &i64) and passes --both-settings; issue probe prints 7; 17 programs matching over a get or [] plus match_ref_map_key and a_reach_off_a_map_read: 19 passed; packages/logic nikaia test: 54 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `match` over a map's `get` or `[]` of a number, `bool` or `char` binds a copy of the value; `return id` from the arm no longer fails in rustc with `&i64` (#1313).
Issue: complete
Owner: none
Comment: none
Friction: the commit that rewrites sv_smtlib's fold cannot be lowered by HEAD's binary (it hits the very bug); needed a two-stage build with the old sv_smtlib.nika set aside
Disk freed: none (target/nikaia-project-tests 3.0G, / 9.1G free; no new cache entry over 100 MB; scratch target/i1313 removed)
Reviewed: e5264fd60e5098b1c6092106893815d0b6a55f0d90a953a959d8defae72035ef
Pushed: local b533941b8c433d9da1c22ef579f00cf571617556
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
